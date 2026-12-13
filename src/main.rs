//! cs-rs — Character Story generator + humanizer engine.
//!
//! Server lokal (tiny_http) yang memanggil endpoint OpenAI-compatible, lalu
//! menjalankan hasilnya lewat engine humanizer (pola tell AI) dan cek
//! kemiripan n-gram terhadap arsip cerita sendiri.

mod humanize;
mod prompt;
mod providers;
mod ui;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tiny_http::{Header, Method, Server};

// Endpoint, key, dan model sengaja TIDAK ditanam di binary. Repo ini publik,
// jadi nilai default apa pun di sini akan terbaca siapa pun yang mengunduh
// binary-nya. Isi lewat cs.env (lihat cs.env.example) atau environment variable.
const DEFAULT_ENDPOINT: &str = "";
const DEFAULT_KEY: &str = "";
const DEFAULT_MODEL: &str = "";
const DEFAULT_FALLBACK: &str = "";

/// User-Agent browser. Cloudflare di depan gateway membalas 403 "error code:
/// 1010" untuk UA klien non-browser, jadi tanpa ini seluruh request ditolak
/// sebelum sampai ke gateway.
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36";

// ------------------------------------------------------------------ config ---

#[derive(Clone, Debug)]
struct Cfg {
    endpoint: String,
    model: String,
    fallbacks: Vec<String>,
    bind: String,
    port: u16,
    data_dir: String,
    registry: providers::Registry,
    providers_first: bool,
}

fn env_file() -> HashMap<String, String> {
    let mut m = HashMap::new();
    for path in ["./cs.env", "../cs.env"] {
        if let Ok(s) = std::fs::read_to_string(path) {
            for line in s.lines() {
                let l = line.trim();
                if l.is_empty() || l.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = l.split_once('=') {
                    m.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }
    }
    m
}

fn pick(env: &HashMap<String, String>, key: &str, default: &str) -> String {
    if let Ok(v) = std::env::var(key) {
        if !v.trim().is_empty() {
            return v;
        }
    }
    if let Some(v) = env.get(key) {
        if !v.trim().is_empty() {
            return v.clone();
        }
    }
    default.to_string()
}

fn cfg() -> Cfg {
    let env = env_file();
    let fallbacks: Vec<String> = pick(&env, "CS_MODEL_FALLBACK", DEFAULT_FALLBACK)
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let endpoint = pick(&env, "CS_ENDPOINT", DEFAULT_ENDPOINT);
    let key = pick(&env, "CS_API_KEY", DEFAULT_KEY);
    let model = pick(&env, "CS_MODEL", DEFAULT_MODEL);

    let default = providers::Provider::new(
        "default",
        providers::Kind::OpenAi,
        &endpoint,
        &key,
        Vec::new(),
    );
    let registry = providers::Registry::load(default, &pick(&env, "CS_PROVIDERS", ""));
    let providers_first = matches!(
        pick(&env, "CS_PROVIDERS_FIRST", "0").trim(),
        "1" | "true" | "yes" | "on"
    );

    Cfg {
        endpoint,
        model,
        fallbacks,
        bind: pick(&env, "CS_BIND", "127.0.0.1"),
        port: pick(&env, "CS_PORT", "8787").parse().unwrap_or(8787),
        data_dir: pick(&env, "CS_DATA", "./data"),
        registry,
        providers_first,
    }
}

// --------------------------------------------------------------------- llm ---

fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .build();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(240)))
        .http_status_as_error(false)
        .tls_config(tls)
        .build();
    config.into()
}

struct CallOut {
    text: String,
    model: String,
    ms: u128,
}

/// Panggil endpoint, coba `models` berurutan kalau model sebelumnya di-limit
/// atau upstream-nya mati. Error dikumpulkan supaya UI bisa nampilin semuanya.
fn chat(
    cfg: &Cfg,
    models: &[String],
    system: &str,
    user: &str,
    max_tokens: u32,
    temp: f64,
) -> Result<CallOut, String> {
    let a = agent();
    let mut errs: Vec<String> = Vec::new();
    for m in models {
        let target = cfg.registry.resolve(m);
        let p = cfg.registry.provider(&target);
        if p.key.is_empty() {
            errs.push(format!(
                "{}: provider \"{}\" belum punya key (isi tab Setelan di website, providers.json, atau CS_API_KEY)",
                m, p.name
            ));
            continue;
        }
        let prep = providers::prepare(p, &target.model, system, user, max_tokens, temp);

        let started = Instant::now();
        // Tunnel cloudflare yang flap bikin satu percobaan gagal padahal 5 detik
        // kemudian hidup. Jadi satu percobaan ulang untuk error transport dan
        // 5xx (bukan untuk 429, karena rate limit tidak hilang dalam 2 detik).
        let mut attempt = 0usize;
        let (status, body) = loop {
            attempt += 1;
            let mut rb = a.post(&prep.url).header("User-Agent", UA);
            for (hk, hv) in &prep.headers {
                rb = rb.header(hk.as_str(), hv.as_str());
            }
            let sent = rb.send(prep.body.as_str());

            match sent {
                Ok(mut resp) => {
                    let st = resp.status().as_u16();
                    let b = resp.body_mut().read_to_string().unwrap_or_default();
                    let retryable = matches!(st, 502 | 503 | 504 | 520 | 522 | 523 | 524 | 530);
                    if retryable && attempt < 3 {
                        std::thread::sleep(Duration::from_secs(2 * attempt as u64));
                        continue;
                    }
                    break (st, b);
                }
                Err(e) => {
                    if attempt < 2 {
                        std::thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                    errs.push(format!(
                        "{}: tidak bisa konek endpoint {} - {}",
                        m, p.endpoint, e
                    ));
                    break (0u16, String::new());
                }
            }
        };

        if status == 0 {
            continue;
        }
        if status != 200 {
            // Pakai verdict() supaya UI nampilin sebabnya (tunnel mati, kuota
            // habis, token salah), bukan dinding HTML mentah dari Cloudflare.
            let (v, fallback_hint) = verdict(status, &body, false);
            let hint = providers::hint(p.kind, status, &body).unwrap_or(fallback_hint);
            let short: String = body.chars().take(140).collect::<String>().replace('\n', " ");
            let extra = if v == "error lain" && !short.trim().is_empty() {
                format!(" | {}", short)
            } else {
                String::new()
            };
            errs.push(format!(
                "{} [{}]: {} (HTTP {}) - {}{}",
                m, p.name, v, status, hint, extra
            ));
            continue;
        }
        let text = providers::extract(p.kind, &body);
        let t = text.trim().to_string();
        if t.len() < 40 {
            errs.push(format!(
                "{}: isi kosong / kepotong ({} char, naikkan max_tokens)",
                m,
                t.len()
            ));
            continue;
        }
        return Ok(CallOut {
            text: t,
            model: m.clone(),
            ms: started.elapsed().as_millis(),
        });
    }
    let joined = errs.join(" | ");
    let hint = if joined.contains("tunnel mati") {
        " (endpoint-nya lewat tunnel cloudflare yang sedang mati; arahkan CS_ENDPOINT ke gateway lokal, mis. http://127.0.0.1:20128/v1)"
    } else {
        ""
    };
    Err(format!("semua model gagal -> {}{}", joined, hint))
}

// ---------------------------------------------------------------- similarity ---

fn norm_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

fn shingles(text: &str, n: usize) -> HashSet<String> {
    let w = norm_words(text);
    let mut out = HashSet::new();
    if w.len() < n {
        if !w.is_empty() {
            out.insert(w.join(" "));
        }
        return out;
    }
    for i in 0..=(w.len() - n) {
        out.insert(w[i..i + n].join(" "));
    }
    out
}

/// Berapa persen dari teks A yang juga muncul di B (containment 6-gram).
fn similarity(a: &str, b: &str) -> f64 {
    let sa = shingles(a, 6);
    let sb = shingles(b, 6);
    if sa.is_empty() || sb.is_empty() {
        return 0.0;
    }
    let inter = sa.intersection(&sb).count() as f64;
    (inter / sa.len() as f64) * 100.0
}

fn lib_path(cfg: &Cfg) -> String {
    format!("{}/library.jsonl", cfg.data_dir.trim_end_matches('/'))
}

fn lib_all(cfg: &Cfg) -> Vec<Value> {
    let p = lib_path(cfg);
    let mut out = Vec::new();
    if let Ok(s) = std::fs::read_to_string(&p) {
        for line in s.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(v) = serde_json::from_str::<Value>(line) {
                out.push(v);
            }
        }
    }
    out
}

fn lib_write(cfg: &Cfg, items: &[Value]) -> Result<(), String> {
    std::fs::create_dir_all(&cfg.data_dir).map_err(|e| e.to_string())?;
    let mut s = String::new();
    for it in items {
        s.push_str(&it.to_string());
        s.push('\n');
    }
    std::fs::write(lib_path(cfg), s).map_err(|e| e.to_string())
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

// ------------------------------------------------------------------ helpers ---

fn report_json(r: &humanize::Report) -> Value {
    let tells: Vec<Value> = r
        .tells
        .iter()
        .map(|t| {
            json!({
                "id": t.id, "name": t.name, "group": t.group, "weight": t.weight,
                "count": t.count, "samples": t.samples, "fix": t.fix
            })
        })
        .collect();
    let total: usize = r.tells.iter().map(|t| t.count).sum();
    json!({
        "score": r.score,
        "words": r.words,
        "paragraphs": r.paragraphs,
        "sentences": r.sentences,
        "avg_sentence_words": r.avg_sentence_words,
        "burstiness": r.burstiness,
        "type_token": r.type_token,
        "notes": r.notes,
        "tells": tells,
        "tell_total": total,
    })
}

fn edits_json(e: &[humanize::Edit]) -> Value {
    Value::Array(
        e.iter()
            .map(|x| json!({"label": x.label, "count": x.count}))
            .collect(),
    )
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").trim().to_string()
}

fn num(v: &Value, k: &str, d: u32) -> u32 {
    v[k].as_u64().map(|x| x as u32).unwrap_or(d)
}

fn fields_from(v: &Value) -> prompt::Fields {
    let lang = s(v, "language");
    let style = s(v, "style");
    prompt::Fields {
        name: s(v, "name"),
        age: s(v, "age"),
        dob: s(v, "dob"),
        pob: s(v, "pob"),
        gender: s(v, "gender"),
        job: s(v, "job"),
        vibe: s(v, "vibe"),
        language: if lang.is_empty() {
            "indonesian".into()
        } else {
            lang
        },
        style: if style.is_empty() {
            "narator-dingin".into()
        } else {
            style
        },
        plot: s(v, "plot"),
        ending: s(v, "ending"),
        traits: s(v, "traits"),
        physical: s(v, "physical"),
        hobby: s(v, "hobby"),
        residence: s(v, "residence"),
        family: s(v, "family"),
        economy: s(v, "economy"),
        extra: s(v, "extra"),
        words: num(v, "words", 420).clamp(150, 1200),
        paragraphs: num(v, "paragraphs", 4).clamp(2, 8),
        seed: v["seed"].as_u64().unwrap_or(now_ms() as u64),
    }
}

fn add_model(out: &mut Vec<String>, m: &str) {
    let m = m.trim();
    if !m.is_empty() && !out.iter().any(|x| x == m) {
        out.push(m.to_string());
    }
}

/// Urutan percobaan: (opsional chain providers.json), model utama, fallback,
/// lalu sisa chain. Entry chain boleh `nama@model` untuk provider lain.
fn model_list(cfg: &Cfg) -> Vec<String> {
    let mut models: Vec<String> = Vec::new();
    if cfg.providers_first {
        for m in &cfg.registry.chain {
            add_model(&mut models, m);
        }
    }
    add_model(&mut models, &cfg.model);
    for m in &cfg.fallbacks {
        add_model(&mut models, m);
    }
    if !cfg.providers_first {
        for m in &cfg.registry.chain {
            add_model(&mut models, m);
        }
    }
    models
}

fn with_override(models: &[String], over: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if !over.is_empty() {
        out.push(over.to_string());
    }
    for m in models {
        if !out.contains(m) {
            out.push(m.clone());
        }
    }
    out
}

/// Terapkan kunci dari browser (tab Setelan) ke salinan config. Key cuma lewat
/// request ini, tidak disimpan di arsip atau log mana pun. Saat BYOK aktif,
/// fallback chain dan provider server dimatikan: cuma satu model BYOK dicoba.
fn apply_byok(base: &Cfg, v: &Value) -> Result<(Cfg, bool), String> {
    match providers::byok_from(v) {
        Err(e) => Err(e),
        Ok(None) => Ok((base.clone(), false)),
        Ok(Some((prov, byok_model))) => {
            let mut c = base.clone();
            c.endpoint = prov.endpoint.clone();
            c.registry.default = prov;
            c.registry.named.clear();
            c.registry.chain.clear();
            c.fallbacks.clear();
            c.providers_first = false;
            let m = if !byok_model.is_empty() {
                byok_model
            } else {
                providers::strip_provider(s(v, "model"))
            };
            if !m.is_empty() {
                c.model = m;
            }
            Ok((c, true))
        }
    }
}

fn models_for(cfg: &Cfg, v: &Value, byok: bool) -> Vec<String> {
    let list = model_list(cfg);
    if byok {
        list.into_iter().take(1).collect()
    } else {
        with_override(&list, &s(v, "model"))
    }
}

fn max_similarity(cfg: &Cfg, text: &str) -> (f64, String) {

    let mut worst = 0.0f64;
    let mut who = String::new();
    for item in lib_all(cfg) {
        let t = item["text"].as_str().unwrap_or("");
        if t.is_empty() {
            continue;
        }
        let sim = similarity(text, t);
        if sim > worst {
            worst = sim;
            who = item["title"].as_str().unwrap_or("(tanpa judul)").to_string();
        }
    }
    (worst, who)
}

// ------------------------------------------------------------ handlers api ---

fn handle_generate(cfg: &Cfg, body: &str) -> Value {
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(e) => {
            return json!({"ok": false, "error": format!("body bukan JSON valid: {}", e)})
        }
    };
    let (cfg_owned, byok) = match apply_byok(cfg, &v) {
        Ok(x) => x,
        Err(e) => return json!({"ok": false, "error": e}),
    };
    let cfg = &cfg_owned;
    let variants = num(&v, "variants", 1).clamp(1, 4);
    let pass2 = v["pass2"].as_bool().unwrap_or(true);
    let temp = v["temperature"].as_f64().unwrap_or(0.95);
    let max_tokens = num(&v, "max_tokens", 9000).clamp(2000, 32000);
    let models = models_for(cfg, &v, byok);

    let mut results: Vec<Value> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for i in 0..variants {
        let mut f = fields_from(&v);
        f.seed = f.seed.wrapping_add(i as u64 * 7919);
        let sysp = prompt::system_prompt(&f);
        let usrp = prompt::user_prompt(&f);

        let first = match chat(cfg, &models, &sysp, &usrp, max_tokens, temp) {
            Ok(o) => o,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };

        let mut model_used = first.model.clone();
        let mut total_ms = first.ms;
        let raw = first.text.clone();

        // pass 1: rule engine
        let mut h = humanize::humanize(&raw);

        // pass 2 (opsional): model merapikan draftnya sendiri, lalu rule engine lagi
        if pass2 {
            let rsys = prompt::rewrite_system(&f.language);
            let rusr = prompt::rewrite_user(&h.text);
            if let Ok(o) = chat(cfg, &models, &rsys, &rusr, max_tokens, 0.7) {
                model_used = format!("{}+{}", model_used, o.model);
                total_ms += o.ms;
                let h2 = humanize::humanize(&o.text);
                if h2.after.score >= h.after.score && h2.after.words >= 150 {
                    h = h2;
                }
            }
        }

        let (sim, sim_with) = max_similarity(cfg, &h.text);
        results.push(json!({
            "variant": i + 1,
            "story": h.text,
            "raw": raw,
            "before": report_json(&h.before),
            "after": report_json(&h.after),
            "edits": edits_json(&h.edits),
            "similarity": (sim * 10.0).round() / 10.0,
            "similar_to": sim_with,
            "model": model_used,
            "ms": total_ms,
            "title": format!(
                "{} - {}",
                if f.name.is_empty() { "Tanpa Nama".to_string() } else { f.name.clone() },
                f.job
            ),
        }));
    }

    if results.is_empty() {
        return json!({"ok": false, "error": errors.join(" | "), "models": models});
    }
    json!({"ok": true, "results": results, "errors": errors, "models": models})
}

fn handle_rewrite(cfg: &Cfg, body: &str) -> Value {
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(e) => {
            return json!({"ok": false, "error": format!("body bukan JSON valid: {}", e)})
        }
    };
    let text = s(&v, "text");
    if text.trim().is_empty() {
        return json!({"ok": false, "error": "teks kosong"});
    }
    let (cfg_owned, byok) = match apply_byok(cfg, &v) {
        Ok(x) => x,
        Err(e) => return json!({"ok": false, "error": e}),
    };
    let cfg = &cfg_owned;
    let lang = s(&v, "language");
    let language = if lang.is_empty() {
        "indonesian".to_string()
    } else {
        lang
    };
    match chat(
        cfg,
        &models_for(cfg, &v, byok),
        &prompt::rewrite_system(&language),
        &prompt::rewrite_user(&text),
        num(&v, "max_tokens", 9000).clamp(2000, 32000),
        0.7,
    ) {
        Ok(o) => {
            let h = humanize::humanize(&o.text);
            json!({
                "ok": true, "story": h.text, "raw": o.text,
                "before": report_json(&h.before), "after": report_json(&h.after),
                "edits": edits_json(&h.edits), "model": o.model, "ms": o.ms
            })
        }
        Err(e) => json!({"ok": false, "error": e}),
    }
}

fn handle_save(cfg: &Cfg, body: &str) -> Value {
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(e) => {
            return json!({"ok": false, "error": format!("body bukan JSON valid: {}", e)})
        }
    };
    let text = s(&v, "text");
    if text.trim().is_empty() {
        return json!({"ok": false, "error": "teks kosong"});
    }
    let mut items = lib_all(cfg);
    let id = now_ms().to_string();
    let title = if s(&v, "title").is_empty() {
        "Tanpa judul".to_string()
    } else {
        s(&v, "title")
    };
    let rec = json!({
        "id": id,
        "title": title,
        "text": text,
        "words": norm_words(&text).len(),
        "score": v["score"].as_u64().unwrap_or(0),
        "model": s(&v, "model"),
        "created_ms": now_ms() as u64,
    });
    items.push(rec.clone());
    match lib_write(cfg, &items) {
        Ok(_) => json!({"ok": true, "item": rec, "total": items.len()}),
        Err(e) => json!({"ok": false, "error": e}),
    }
}

fn handle_delete(cfg: &Cfg, body: &str) -> Value {
    let v: Value = serde_json::from_str(body).unwrap_or(json!({}));
    let id = s(&v, "id");
    let items = lib_all(cfg);
    let before = items.len();
    let kept: Vec<Value> = items
        .into_iter()
        .filter(|i| i["id"].as_str() != Some(id.as_str()))
        .collect();
    match lib_write(cfg, &kept) {
        Ok(_) => json!({"ok": true, "removed": before - kept.len(), "total": kept.len()}),
        Err(e) => json!({"ok": false, "error": e}),
    }
}

/// Ambil katalog model dari satu provider. Gemini punya bentuk respons sendiri.
fn fetch_models(p: &providers::Provider) -> Result<Vec<String>, String> {
    let a = agent();
    let (url, use_bearer) = match p.kind {
        providers::Kind::Gemini => (
            format!("{}/v1beta/models?key={}", p.endpoint, p.key),
            false,
        ),
        _ => (format!("{}/models", p.endpoint), true),
    };
    let mut rb = a.get(&url).header("User-Agent", UA);
    if use_bearer && !p.key.is_empty() {
        rb = rb.header("Authorization", &format!("Bearer {}", p.key));
    }
    match rb.call() {
        Ok(mut r) => {
            let status = r.status().as_u16();
            let body = r.body_mut().read_to_string().unwrap_or_default();
            if status != 200 {
                let head: String = body.chars().take(160).collect();
                return Err(format!("HTTP {} - {}", status, head.replace('\n', " ")));
            }
            let v: Value = serde_json::from_str(&body)
                .map_err(|_| format!("respons tidak dikenali: {}", body.chars().take(160).collect::<String>()))?;
            let ids: Vec<String> = match p.kind {
                providers::Kind::Gemini => v["models"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|m| m["name"].as_str())
                            .map(|n| n.trim_start_matches("models/").to_string())
                            .collect()
                    })
                    .unwrap_or_default(),
                _ => v["data"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|m| m["id"].as_str().map(|x| x.to_string()))
                            .collect()
                    })
                    .unwrap_or_default(),
            };
            Ok(ids)
        }
        Err(e) => Err(e.to_string()),
    }
}

fn handle_models(cfg: &Cfg) -> Value {
    let mut out: Vec<String> = Vec::new();
    let mut sources: Vec<Value> = Vec::new();

    let d = &cfg.registry.default;
    if d.configured() {
        match fetch_models(d) {
            Ok(ids) => {
                for id in &ids {
                    add_model(&mut out, id);
                }
                sources.push(json!({
                    "provider": "default", "kind": d.kind.as_str(),
                    "count": ids.len(), "ok": true
                }));
            }
            Err(e) => sources.push(json!({
                "provider": "default", "kind": d.kind.as_str(), "ok": false, "error": e
            })),
        }
    } else {
        sources.push(json!({
            "provider": "default", "kind": d.kind.as_str(), "ok": false,
            "error": "CS_ENDPOINT / CS_API_KEY belum diisi"
        }));
    }

    for p in &cfg.registry.named {
        if !p.configured() {
            sources.push(json!({
                "provider": p.name, "kind": p.kind.as_str(), "ok": false,
                "error": "key belum diset"
            }));
            continue;
        }
        let (ids, err) = if !p.models.is_empty() {
            (p.models.clone(), None)
        } else {
            match fetch_models(p) {
                Ok(i) => (i, None),
                Err(e) => (Vec::new(), Some(e)),
            }
        };
        // Provider lain ditandai `nama@model` supaya tidak bentrok dengan id
        // bergaris miring yang sudah dipakai gateway default.
        for id in &ids {
            add_model(&mut out, &format!("{}@{}", p.name, id));
        }
        sources.push(json!({
            "provider": p.name, "kind": p.kind.as_str(),
            "count": ids.len(), "ok": err.is_none(), "error": err
        }));
    }

    json!({"ok": !out.is_empty(), "models": out, "sources": sources})
}

// ---------------------------------------------------------------- diagnose ---

/// Terjemahkan status + body gateway jadi satu kalimat yang bisa dibaca.
fn verdict(status: u16, body: &str, has_content: bool) -> (&'static str, &'static str) {
    let b = body.to_lowercase();
    if status == 200 && has_content {
        return ("ok", "siap dipakai");
    }
    if status == 200 {
        return (
            "200 tapi isi kosong",
            "model reasoning kehabisan jatah token, naikkan max_tokens",
        );
    }
    if status == 0 {
        return ("tidak bisa konek", "DNS, TLS, atau timeout. cek jaringan");
    }
    if matches!(status, 520 | 521 | 522 | 523 | 524 | 530) || b.contains("cloudflare tunnel") {
        return (
            "tunnel mati",
            "cloudflared di server gateway mati atau alamatnya berubah. hidupkan ulang atau pindah ke alamat tetap",
        );
    }
    if b.contains("freeusagelimiterror") || b.contains("free usage limit") {
        return ("kuota gratis habis", "tunggu reset, atau pakai akun atau model lain");
    }
    if b.contains("exceeded your current quota") || b.contains("insufficient_quota") {
        return (
            "kuota upstream habis",
            "API key upstream di gateway kehabisan kuota atau billing-nya mati",
        );
    }
    if b.contains("authorization failed") || b.contains("rejected token") || b.contains("invalid api key") {
        return (
            "token upstream ditolak",
            "API key upstream yang dipasang di gateway salah atau sudah dicabut",
        );
    }
    if status == 401 {
        return ("token gateway salah", "cek API Key di tab Setelan website atau CS_API_KEY di cs.env");
    }
    if status == 403 || b.contains("1010") {
        return (
            "diblokir cloudflare",
            "cloudflare nolak fingerprint klien, bukan kode gateway",
        );
    }
    if status == 404 {
        return ("model tidak ada", "id model salah atau sudah dicabut dari gateway");
    }
    if status == 429 {
        return ("kena rate limit", "terlalu sering, jeda beberapa menit");
    }
    ("error lain", "lihat kolom detail")
}

fn diagnose(cfg: &Cfg) -> Value {
    let a = agent();
    let mut rows: Vec<Value> = Vec::new();
    let mut working: Vec<String> = Vec::new();

    let list = model_list(cfg);
    if list.is_empty() {
        return json!({
            "ok": false,
            "summary": "Model belum diisi. Isi kolom Model di tab Setelan, atau ambil daftar model dulu.",
            "working": working,
            "rows": rows,
            "endpoint": cfg.endpoint,
        });
    }
    for m in list {
        let target = cfg.registry.resolve(&m);
        let p = cfg.registry.provider(&target);
        if p.key.is_empty() {
            rows.push(json!({
                "model": m, "provider": p.name, "status": 0,
                "verdict": "key belum diset",
                "hint": "isi providers.json atau CS_API_KEY",
                "ms": 0, "detail": ""
            }));
            continue;
        }
        let prep = providers::prepare(p, &target.model, "", "Balas satu kata: SIAP", 2500, 0.7);
        let started = Instant::now();
        let mut rb = a.post(&prep.url).header("User-Agent", UA);
        for (hk, hv) in &prep.headers {
            rb = rb.header(hk.as_str(), hv.as_str());
        }
        let (status, body) = match rb.send(prep.body.as_str()) {
            Ok(mut r) => {
                let st = r.status().as_u16();
                let b = r.body_mut().read_to_string().unwrap_or_default();
                (st, b)
            }
            Err(e) => (0u16, format!("transport error: {}", e)),
        };
        let (has, detail) = if status == 200 {
            let t = providers::extract(p.kind, &body);
            (t.trim().len() >= 2, t.chars().take(60).collect::<String>())
        } else {
            (false, body.chars().take(160).collect::<String>())
        };
        let (v, fallback_hint) = verdict(status, &body, has);
        let hint = providers::hint(p.kind, status, &body).unwrap_or(fallback_hint);
        if v == "ok" {
            working.push(m.clone());
        }
        rows.push(json!({
            "model": m,
            "provider": p.name,
            "status": status,
            "verdict": v,
            "hint": hint,
            "ms": started.elapsed().as_millis(),
            "detail": detail.replace('\n', " "),
        }));
    }

    let summary = if working.is_empty() {
        "Tidak ada satu model pun yang jalan sekarang. Gateway atau kuota upstream-nya bermasalah, bukan aplikasinya.".to_string()
    } else {
        format!("{} model jalan: {}", working.len(), working.join(", "))
    };
    json!({
        "ok": !working.is_empty(),
        "summary": summary,
        "working": working,
        "rows": rows,
        "endpoint": cfg.endpoint,
    })
}

/// Ringkasan provider tanpa pernah menampilkan key-nya.
fn registry_info(cfg: &Cfg) -> Vec<Value> {
    let d = &cfg.registry.default;
    let mut out = vec![json!({
        "name": "default",
        "kind": d.kind.as_str(),
        "endpoint": d.endpoint,
        "key_set": !d.key.is_empty(),
        "models": if cfg.model.is_empty() { Vec::<String>::new() } else { vec![cfg.model.clone()] },
    })];
    for p in &cfg.registry.named {
        out.push(json!({
            "name": p.name,
            "kind": p.kind.as_str(),
            "endpoint": p.endpoint,
            "key_set": !p.key.is_empty(),
            "models": p.models,
        }));
    }
    out
}

// ------------------------------------------------------------------- server ---

fn cors() -> Header {
    Header::from_bytes("Access-Control-Allow-Origin", "*").unwrap()
}

fn header_ct(kind: &str) -> Header {
    Header::from_bytes("Content-Type", kind).unwrap()
}

fn respond_json(req: tiny_http::Request, code: u16, v: Value) {
    let body = v.to_string();
    let r = tiny_http::Response::from_string(body)
        .with_status_code(code)
        .with_header(header_ct("application/json; charset=utf-8"))
        .with_header(cors());
    let _ = req.respond(r);
}

fn respond_html(req: tiny_http::Request, html: &str) {
    let r = tiny_http::Response::from_string(html)
        .with_header(header_ct("text/html; charset=utf-8"))
        .with_header(cors());
    let _ = req.respond(r);
}

fn route(cfg: &Cfg, mut req: tiny_http::Request) {
    let raw_url = req.url().to_string();
    let path = raw_url.split('?').next().unwrap_or("/").to_string();
    let method = req.method().clone();

    if method == Method::Options {
        let r = tiny_http::Response::empty(204)
            .with_header(cors())
            .with_header(Header::from_bytes("Access-Control-Allow-Headers", "Content-Type").unwrap())
            .with_header(
                Header::from_bytes("Access-Control-Allow-Methods", "GET, POST, OPTIONS").unwrap(),
            );
        let _ = req.respond(r);
        return;
    }

    if method == Method::Get {
        match path.as_str() {
            "/" | "/index.html" => respond_html(req, ui::INDEX),
            "/api/health" => respond_json(
                req,
                200,
                json!({
                    "ok": true,
                    "model": cfg.model,
                    "fallbacks": cfg.fallbacks,
                    "endpoint": if cfg.endpoint.is_empty() { "(belum diset)" } else { cfg.endpoint.as_str() },
                    "data_dir": cfg.data_dir,
                    "library": lib_all(cfg).len(),
                    "version": env!("CARGO_PKG_VERSION"),
                    "providers": registry_info(cfg),
                    "provider_source": if cfg.registry.source.is_empty() { "(tidak ada providers.json)" } else { cfg.registry.source.as_str() },
                }),
            ),
            "/api/library" => {
                let mut items = lib_all(cfg);
                items.reverse();
                let list: Vec<Value> = items
                    .iter()
                    .map(|i| {
                        json!({
                            "id": i["id"], "title": i["title"], "words": i["words"],
                            "score": i["score"], "created_ms": i["created_ms"], "model": i["model"]
                        })
                    })
                    .collect();
                respond_json(req, 200, json!({"ok": true, "items": list}));
            }
            "/api/models" => respond_json(req, 200, handle_models(cfg)),
            "/api/diagnose" => respond_json(req, 200, diagnose(cfg)),
            _ => respond_json(req, 404, json!({"ok": false, "error": "rute tidak ada"})),
        }
        return;
    }

    if method == Method::Post {
        let mut body = String::new();
        if let Err(e) = req.as_reader().read_to_string(&mut body) {
            respond_json(
                req,
                400,
                json!({"ok": false, "error": format!("gagal baca body: {}", e)}),
            );
            return;
        }
        match path.as_str() {
            "/api/generate" => {
                let out = handle_generate(cfg, &body);
                let code = if out["ok"] == json!(true) { 200 } else { 502 };
                respond_json(req, code, out);
            }
            "/api/rewrite" => {
                let out = handle_rewrite(cfg, &body);
                let code = if out["ok"] == json!(true) { 200 } else { 502 };
                respond_json(req, code, out);
            }
            // Varian POST buat BYOK dari tab Setelan. Tanpa field byok*, sama seperti GET.
            "/api/models" => {
                let v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
                match apply_byok(cfg, &v) {
                    Ok((eff, _)) => respond_json(req, 200, handle_models(&eff)),
                    Err(e) => respond_json(req, 400, json!({"ok": false, "error": e})),
                }
            }
            "/api/diagnose" => {
                let v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
                match apply_byok(cfg, &v) {
                    Ok((eff, _)) => respond_json(req, 200, diagnose(&eff)),
                    Err(e) => respond_json(req, 400, json!({"ok": false, "error": e})),
                }
            }
            "/api/humanize" => {
                let v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
                let text = s(&v, "text");
                let h = humanize::humanize(&text);
                respond_json(
                    req,
                    200,
                    json!({
                        "ok": true, "story": h.text,
                        "before": report_json(&h.before), "after": report_json(&h.after),
                        "edits": edits_json(&h.edits)
                    }),
                );
            }
            "/api/scan" => {
                let v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
                let text = s(&v, "text");
                let r = humanize::analyze(&text);
                respond_json(req, 200, json!({"ok": true, "report": report_json(&r)}));
            }
            "/api/similarity" => {
                let v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
                let text = s(&v, "text");
                let mut rows: Vec<Value> = Vec::new();
                if let Some(arr) = v["refs"].as_array() {
                    for (i, r) in arr.iter().enumerate() {
                        let t = r.as_str().unwrap_or("");
                        rows.push(json!({
                            "label": format!("teks pembanding {}", i + 1),
                            "similarity": (similarity(&text, t) * 10.0).round() / 10.0
                        }));
                    }
                }
                for item in lib_all(cfg) {
                    let t = item["text"].as_str().unwrap_or("");
                    rows.push(json!({
                        "label": item["title"].as_str().unwrap_or("(tanpa judul)"),
                        "similarity": (similarity(&text, t) * 10.0).round() / 10.0,
                        "id": item["id"]
                    }));
                }
                rows.sort_by(|a, b| {
                    b["similarity"]
                        .as_f64()
                        .unwrap_or(0.0)
                        .partial_cmp(&a["similarity"].as_f64().unwrap_or(0.0))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                respond_json(req, 200, json!({"ok": true, "rows": rows}));
            }
            "/api/save" => {
                let out = handle_save(cfg, &body);
                let code = if out["ok"] == json!(true) { 200 } else { 400 };
                respond_json(req, code, out);
            }
            "/api/delete" => {
                let out = handle_delete(cfg, &body);
                respond_json(req, 200, out);
            }
            "/api/library/get" => {
                let v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
                let id = s(&v, "id");
                let item = lib_all(cfg)
                    .into_iter()
                    .find(|i| i["id"].as_str() == Some(id.as_str()));
                match item {
                    Some(i) => respond_json(req, 200, json!({"ok": true, "item": i})),
                    None => respond_json(req, 404, json!({"ok": false, "error": "tidak ditemukan"})),
                }
            }
            _ => respond_json(req, 404, json!({"ok": false, "error": "rute tidak ada"})),
        }
        return;
    }

    respond_json(req, 405, json!({"ok": false, "error": "method tidak didukung"}));
}

fn main() {
    let cfg = Arc::new(cfg());
    let addr = format!("{}:{}", cfg.bind, cfg.port);
    let server = match Server::http(&addr) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            eprintln!("gagal bind {} -> {}", addr, e);
            std::process::exit(1);
        }
    };
    let _ = std::fs::create_dir_all(&cfg.data_dir);
    println!("cs-rs v{} jalan di http://{}", env!("CARGO_PKG_VERSION"), addr);
    println!("model: {} | fallback: {}", cfg.model, cfg.fallbacks.join(", "));
    println!(
        "endpoint: {}",
        if cfg.endpoint.is_empty() {
            "(belum diset)"
        } else {
            cfg.endpoint.as_str()
        }
    );
    if cfg.registry.source.is_empty() {
        println!("provider tambahan: tidak ada (providers.json tidak ditemukan)");
    } else {
        let list: Vec<String> = cfg
            .registry
            .named
            .iter()
            .map(|p| {
                format!(
                    "{} ({}{})",
                    p.name,
                    p.kind.as_str(),
                    if p.configured() { "" } else { ", no key" }
                )
            })
            .collect();
        println!(
            "provider tambahan: {} dari {}",
            if list.is_empty() {
                "kosong".to_string()
            } else {
                list.join(", ")
            },
            cfg.registry.source
        );
    }
    println!(
        "arsip: {}/library.jsonl ({} cerita)",
        cfg.data_dir,
        lib_all(&cfg).len()
    );

    let mut handles = Vec::new();
    for req in server.incoming_requests() {
        let c = cfg.clone();
        let h = std::thread::spawn(move || route(&c, req));
        handles.push(h);
        if handles.len() > 64 {
            handles.retain(|h| !h.is_finished());
        }
    }
}
