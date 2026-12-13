//! Provider multi-API: OpenAI-compatible, Anthropic, dan Gemini native.
//!
//! Satu model dirujuk sebagai `nama@model` (disarankan) atau `nama/model`.
//! Kalau awalan tidak cocok dengan provider yang terdaftar di `providers.json`,
//! seluruh string dianggap id model dan dikirim ke endpoint default dari
//! `cs.env`. Jadi config lama yang modelnya sudah mengandung garis miring
//! (mis. `tokenharbor/deepseek-v4.1-flash:free`) tetap jalan apa adanya.

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    OpenAi,
    Anthropic,
    Gemini,
}

impl Kind {
    pub fn parse(s: &str) -> Kind {
        match s.trim().to_ascii_lowercase().as_str() {
            "anthropic" | "claude" => Kind::Anthropic,
            "gemini" | "google" => Kind::Gemini,
            _ => Kind::OpenAi,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Kind::OpenAi => "openai",
            Kind::Anthropic => "anthropic",
            Kind::Gemini => "gemini",
        }
    }

    /// Endpoint default kalau provider tidak menyebut `endpoint` sendiri.
    fn default_endpoint(self) -> &'static str {
        match self {
            Kind::OpenAi => "https://api.openai.com/v1",
            Kind::Anthropic => "https://api.anthropic.com",
            Kind::Gemini => "https://generativelanguage.googleapis.com",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Provider {
    pub name: String,
    pub kind: Kind,
    pub endpoint: String,
    pub key: String,
    pub models: Vec<String>,
}

impl Provider {
    pub fn new(name: &str, kind: Kind, endpoint: &str, key: &str, models: Vec<String>) -> Provider {
        let ep = endpoint.trim();
        Provider {
            name: name.trim().to_string(),
            kind,
            endpoint: if ep.is_empty() {
                kind.default_endpoint().to_string()
            } else {
                ep.trim_end_matches('/').to_string()
            },
            key: key.trim().to_string(),
            models,
        }
    }

    pub fn configured(&self) -> bool {
        !self.key.is_empty() && !self.endpoint.is_empty()
    }
}

/// Hasil resolve satu string model jadi provider + id model asli.
#[derive(Clone, Debug)]
pub struct Target {
    pub provider: Option<usize>,
    pub model: String,
}

#[derive(Clone, Debug)]
pub struct Registry {
    /// Provider dari `providers.json`, urut nama supaya deterministik.
    pub named: Vec<Provider>,
    /// Provider dari `cs.env` (CS_ENDPOINT / CS_API_KEY / CS_MODEL).
    pub default: Provider,
    /// Urutan model lintas provider dari `providers.json`.
    pub chain: Vec<String>,
    /// Sumber config, buat ditampilkan di /api/health.
    pub source: String,
}

impl Registry {
    /// Baca `providers.json` (opsional). Tanpa file ini aplikasi jalan persis
    /// seperti sebelumnya, cuma satu endpoint OpenAI-compatible.
    pub fn load(default: Provider, explicit_path: &str) -> Registry {
        let mut reg = Registry {
            named: Vec::new(),
            default,
            chain: Vec::new(),
            source: String::new(),
        };

        let path = if !explicit_path.trim().is_empty() {
            explicit_path.trim().to_string()
        } else {
            let mut found = String::new();
            for p in ["providers.json", "../providers.json"] {
                if std::path::Path::new(p).exists() {
                    found = p.to_string();
                    break;
                }
            }
            found
        };
        if path.is_empty() {
            return reg;
        }

        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("providers: gagal baca {} -> {}", path, e);
                return reg;
            }
        };
        let v: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("providers: {} bukan JSON valid, diabaikan -> {}", path, e);
                return reg;
            }
        };
        reg.source = path;

        if let Some(obj) = v["providers"].as_object() {
            for (name, conf) in obj {
                let kind = Kind::parse(conf["kind"].as_str().unwrap_or("openai"));
                let endpoint = conf["endpoint"].as_str().unwrap_or("");
                // keyEnv lebih aman: kunci tidak perlu ditulis di file.
                let key = match conf["keyEnv"].as_str() {
                    Some(var) => std::env::var(var).unwrap_or_default(),
                    None => conf["key"].as_str().unwrap_or("").to_string(),
                };
                let models: Vec<String> = conf["models"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|m| m.as_str().map(|x| x.trim().to_string()))
                            .filter(|x| !x.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                reg.named.push(Provider::new(name, kind, endpoint, &key, models));
            }
            reg.named.sort_by(|a, b| a.name.cmp(&b.name));
        }

        if let Some(arr) = v["chain"].as_array() {
            reg.chain = arr
                .iter()
                .filter_map(|m| m.as_str().map(|x| x.trim().to_string()))
                .filter(|x| !x.is_empty())
                .collect();
        }

        reg
    }

    /// `nama@model` dulu, lalu `nama/model`. Awalan yang tidak dikenal
    /// dianggap bagian dari id model dan tetap pergi ke provider default.
    pub fn resolve(&self, raw: &str) -> Target {
        let raw = raw.trim();
        for sep in ['@', '/'] {
            if let Some((head, tail)) = raw.split_once(sep) {
                let tail = tail.trim();
                if tail.is_empty() {
                    continue;
                }
                let head = head.trim();
                if let Some(i) = self
                    .named
                    .iter()
                    .position(|p| p.name.eq_ignore_ascii_case(head))
                {
                    return Target {
                        provider: Some(i),
                        model: tail.to_string(),
                    };
                }
            }
        }
        Target {
            provider: None,
            model: raw.to_string(),
        }
    }

    pub fn provider(&self, t: &Target) -> &Provider {
        match t.provider {
            Some(i) => &self.named[i],
            None => &self.default,
        }
    }
}

// ------------------------------------------------------------------ request ---

pub struct Prepared {
    pub url: String,
    pub body: String,
    pub headers: Vec<(String, String)>,
}

/// Bentuk request sesuai gaya API tiap provider.
pub fn prepare(
    p: &Provider,
    model: &str,
    system: &str,
    user: &str,
    max_tokens: u32,
    temp: f64,
) -> Prepared {
    match p.kind {
        Kind::OpenAi => {
            let mut messages = Vec::new();
            if !system.trim().is_empty() {
                messages.push(json!({"role": "system", "content": system}));
            }
            messages.push(json!({"role": "user", "content": user}));
            let body = json!({
                "model": model,
                "messages": messages,
                "max_tokens": max_tokens,
                "temperature": temp,
                "top_p": 0.95,
                "presence_penalty": 0.4,
                "frequency_penalty": 0.3,
                "stream": false
            });
            Prepared {
                url: format!("{}/chat/completions", p.endpoint),
                body: body.to_string(),
                headers: vec![
                    ("Content-Type".into(), "application/json".into()),
                    ("Authorization".into(), format!("Bearer {}", p.key)),
                    ("Accept".into(), "application/json".into()),
                ],
            }
        }
        Kind::Anthropic => {
            // Anthropic menolak temperature di luar 0..=1.
            let mut body = json!({
                "model": model,
                "max_tokens": max_tokens,
                "messages": [{"role": "user", "content": user}],
                "temperature": temp.clamp(0.0, 1.0)
            });
            if !system.trim().is_empty() {
                body["system"] = json!(system);
            }
            Prepared {
                url: format!("{}/v1/messages", p.endpoint),
                body: body.to_string(),
                headers: vec![
                    ("Content-Type".into(), "application/json".into()),
                    ("x-api-key".into(), p.key.clone()),
                    ("anthropic-version".into(), "2023-06-01".into()),
                    ("Accept".into(), "application/json".into()),
                ],
            }
        }
        Kind::Gemini => {
            let mut body = json!({
                "contents": [{"role": "user", "parts": [{"text": user}]}],
                "generationConfig": {
                    "temperature": temp,
                    "maxOutputTokens": max_tokens
                }
            });
            if !system.trim().is_empty() {
                body["systemInstruction"] = json!({"parts": [{"text": system}]});
            }
            Prepared {
                url: format!(
                    "{}/v1beta/models/{}:generateContent?key={}",
                    p.endpoint, model, p.key
                ),
                body: body.to_string(),
                headers: vec![("Content-Type".into(), "application/json".into())],
            }
        }
    }
}

// ----------------------------------------------------------------- response ---

fn extract_sse(body: &str) -> String {
    let mut out = String::new();
    for line in body.lines() {
        let l = line.trim_start();
        if let Some(rest) = l.strip_prefix("data:") {
            let rest = rest.trim();
            if rest == "[DONE]" || rest.is_empty() {
                continue;
            }
            if let Ok(v) = serde_json::from_str::<Value>(rest) {
                if let Some(d) = v["choices"][0]["delta"]["content"].as_str() {
                    out.push_str(d);
                }
            }
        }
    }
    out
}

fn extract_openai(body: &str) -> String {
    if body.trim_start().starts_with("data:") {
        return extract_sse(body);
    }
    match serde_json::from_str::<Value>(body) {
        Ok(v) => {
            let msg = &v["choices"][0]["message"];
            let mut t = msg["content"].as_str().unwrap_or("").to_string();
            if t.trim().is_empty() {
                t = msg["reasoning_content"].as_str().unwrap_or("").to_string();
            }
            if t.trim().is_empty() {
                t = v["choices"][0]["text"].as_str().unwrap_or("").to_string();
            }
            t
        }
        Err(_) => String::new(),
    }
}

fn extract_anthropic(body: &str) -> String {
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return String::new(),
    };
    let mut out = String::new();
    if let Some(arr) = v["content"].as_array() {
        for block in arr {
            if let Some(t) = block["text"].as_str() {
                out.push_str(t);
            }
        }
    }
    out
}

fn extract_gemini(body: &str) -> String {
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(_) => return String::new(),
    };
    let mut out = String::new();
    if let Some(cands) = v["candidates"].as_array() {
        if let Some(c) = cands.first() {
            if let Some(parts) = c["content"]["parts"].as_array() {
                for p in parts {
                    if let Some(t) = p["text"].as_str() {
                        out.push_str(t);
                    }
                }
            }
        }
    }
    out
}

pub fn extract(kind: Kind, body: &str) -> String {
    match kind {
        Kind::OpenAi => extract_openai(body),
        Kind::Anthropic => extract_anthropic(body),
        Kind::Gemini => extract_gemini(body),
    }
}

/// Provider "bawa kunci sendiri" (BYOK) dari browser: endpoint, key, kind, dan
/// model yang user ketik di halaman Setelan, dikirim per-request di body JSON
/// (`byokEndpoint`, `byokKey`, `byokKind`, `byokModel`). Tidak pernah disimpan
/// server, D1, arsip, atau log. Semua field kosong berarti tidak ada BYOK dan
/// caller pakai config server seperti biasa.
pub fn byok_from(v: &Value) -> Result<Option<(Provider, String)>, String> {
    let get = |k: &str| {
        v[k]
            .as_str()
            .unwrap_or("")
            .trim()
            .trim_end_matches('/')
            .trim()
            .to_string()
    };
    let key = get("byokKey");
    let endpoint = get("byokEndpoint");
    let kind_raw = get("byokKind");
    let model = get("byokModel");
    if key.is_empty() && endpoint.is_empty() && kind_raw.is_empty() && model.is_empty() {
        return Ok(None);
    }
    if key.is_empty() {
        return Err(
            "API Key browser masih kosong. Isi kolom API Key di tab Setelan, atau kosongkan semua kolom kunci itu"
                .to_string(),
        );
    }
    if key.len() > 1024 || key.chars().any(|c| c.is_whitespace()) {
        return Err("API Key browser tidak valid (terlalu panjang atau mengandung spasi)".to_string());
    }
    if endpoint.len() > 512 {
        return Err("Endpoint browser terlalu panjang".to_string());
    }
    if !endpoint.is_empty() {
        let local = endpoint.starts_with("http://127.0.0.1") || endpoint.starts_with("http://localhost");
        if !endpoint.starts_with("https://") && !local {
            return Err(
                "Endpoint browser harus https:// (http:// hanya boleh untuk 127.0.0.1/localhost), biar key-nya tidak terkirim polos"
                    .to_string(),
            );
        }
    }
    let kind = Kind::parse(&kind_raw);
    Ok(Some((
        Provider::new("browser", kind, &endpoint, &key, Vec::new()),
        strip_provider(model),
    )))
}

/// Buang awalan `nama@` dari id model (format daftar server), sisanya id asli
/// buat endpoint browser. Id bergaris miring seperti `tokenharbor/deepseek...`
/// tidak disentuh karena tidak ada `@`.
pub fn strip_provider(model: String) -> String {
    match model.rsplit_once('@') {
        Some((_, tail)) if !tail.trim().is_empty() => tail.trim().to_string(),
        _ => model.trim().to_string(),
    }
}

/// Alasan kegagalan yang khas per provider, biar pesan errornya bisa dibaca.
pub fn hint(kind: Kind, status: u16, body: &str) -> Option<&'static str> {
    let b = body.to_ascii_lowercase();
    match kind {
        Kind::Anthropic => {
            if b.contains("credit balance is too low") {
                return Some("saldo akun Anthropic habis, isi credit dulu");
            }
            if b.contains("invalid x-api-key") || (status == 401) {
                return Some("x-api-key ditolak, cek key claude");
            }
            if b.contains("model:") && b.contains("not_found") {
                return Some("id model claude tidak dikenal, cek daftar di /api/models");
            }
            None
        }
        Kind::Gemini => {
            if b.contains("api key not valid") || b.contains("api_key_invalid") {
                return Some("key Gemini tidak valid, ambil ulang di AI Studio");
            }
            if b.contains("quota") || status == 429 {
                return Some("kuota Gemini habis atau kena rate limit, tunggu reset");
            }
            if b.contains("not found") && b.contains("model") {
                return Some("id model Gemini salah, biasanya gemini-2.5-flash");
            }
            None
        }
        Kind::OpenAi => None,
    }
}