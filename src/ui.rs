//! Halaman UI, di-embed sebagai satu string biar exe tetap satu file.
//! Tema: putih-biru minimalis (#F8FAFC / blue-600 / border #E2E8F0).

pub const INDEX: &str = r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>CS Generator - Rust + Humanizer</title>
<style>
  :root{
    --bg:#F8FAFC; --card:#FFFFFF; --border:#E2E8F0; --ink:#0F172A; --muted:#64748B;
    --blue:#2563EB; --blue-soft:#EFF6FF; --ok:#0F766E; --warn:#B45309; --bad:#B91C1C;
  }
  *{box-sizing:border-box;-webkit-tap-highlight-color:transparent}
  body{margin:0;background:var(--bg);color:var(--ink);
    font:14px/1.55 "Segoe UI",system-ui,-apple-system,sans-serif}
  header{background:var(--card);border-bottom:1px solid var(--border);padding:14px 20px;
    display:flex;align-items:center;gap:14px;flex-wrap:wrap;position:sticky;top:0;z-index:20}
  .brand{font-weight:650;letter-spacing:-.2px;font-size:16px}
  .brand span{color:var(--blue)}
  .sub{color:var(--muted);font-size:12px}
  .dot{width:8px;height:8px;border-radius:50%;background:#94A3B8;display:inline-block;margin-right:6px}
  .dot.on{background:#10B981}
  .dot.off{background:#EF4444}
  nav{display:flex;gap:4px;padding:10px 20px 0;flex-wrap:wrap}
  nav button{background:transparent;border:1px solid transparent;border-bottom:2px solid transparent;
    padding:8px 14px;border-radius:8px 8px 0 0;cursor:pointer;color:var(--muted);font-size:13px;font-weight:550}
  nav button.active{color:var(--blue);border-color:var(--border);border-bottom-color:var(--blue);background:var(--card)}
  main{padding:18px 20px 60px;max-width:1400px}
  .tab{display:none}.tab.active{display:block}
  .grid{display:grid;grid-template-columns:minmax(320px,420px) 1fr;gap:18px;align-items:start}
  @media(max-width:1000px){.grid{grid-template-columns:1fr}}
  .card{background:var(--card);border:1px solid var(--border);border-radius:12px;padding:16px}
  .card h3{margin:0 0 12px;font-size:13px;text-transform:uppercase;letter-spacing:.6px;color:var(--muted);font-weight:600}
  label{display:block;font-size:12px;color:var(--muted);margin:10px 0 4px;font-weight:550}
  input,select,textarea{width:100%;padding:8px 10px;border:1px solid var(--border);border-radius:8px;
    font:inherit;font-size:13px;background:#fff;color:var(--ink)}
  textarea{resize:vertical;min-height:70px;line-height:1.5}
  input:focus,select:focus,textarea:focus{outline:2px solid var(--blue-soft);border-color:var(--blue)}
  .row{display:grid;grid-template-columns:1fr 1fr;gap:10px}
  .row3{display:grid;grid-template-columns:1fr 1fr 1fr;gap:10px}
  button.btn{background:var(--blue);color:#fff;border:0;border-radius:9px;padding:10px 16px;
    font:inherit;font-weight:600;cursor:pointer}
  button.btn:hover{background:#1D4ED8}
  button.btn:disabled{background:#94A3B8;cursor:default}
  button.ghost{background:#fff;color:var(--ink);border:1px solid var(--border);border-radius:9px;
    padding:8px 12px;font:inherit;font-size:12px;font-weight:550;cursor:pointer}
  button.ghost:hover{border-color:var(--blue);color:var(--blue)}
  .chips{display:flex;gap:6px;flex-wrap:wrap;margin:8px 0}
  .chip{background:var(--blue-soft);color:#1E40AF;border:1px solid #DBEAFE;border-radius:999px;
    padding:2px 10px;font-size:11.5px;font-weight:600}
  .chip.gray{background:#F1F5F9;color:var(--muted);border-color:var(--border)}
  .chip.good{background:#ECFDF5;color:var(--ok);border-color:#D1FAE5}
  .chip.bad{background:#FEF2F2;color:var(--bad);border-color:#FEE2E2}
  .story{border:1px solid var(--border);border-radius:10px;padding:16px 18px;background:#fff;
    white-space:pre-wrap;line-height:1.72;font-size:14.5px}
  table{width:100%;border-collapse:collapse;font-size:12.5px}
  th,td{text-align:left;padding:7px 8px;border-bottom:1px solid var(--border);vertical-align:top}
  th{color:var(--muted);font-weight:600;font-size:11px;text-transform:uppercase;letter-spacing:.4px}
  .mono{font-family:Consolas,Menlo,monospace;font-size:11.5px}
  .muted{color:var(--muted)}
  .empty{border:1px dashed var(--border);border-radius:12px;padding:40px 20px;text-align:center;color:var(--muted)}
  .bar{height:6px;background:#E2E8F0;border-radius:999px;overflow:hidden;margin:6px 0 2px}
  .bar i{display:block;height:100%;background:var(--blue)}
  .note{font-size:12.5px;color:#92400E;background:#FFFBEB;border:1px solid #FDE68A;border-radius:8px;
    padding:8px 10px;margin-top:8px}
  .err{font-size:12.5px;color:var(--bad);background:#FEF2F2;border:1px solid #FECACA;border-radius:8px;
    padding:8px 10px;margin-top:8px;white-space:pre-wrap}
  .log{font-family:Consolas,monospace;font-size:11.5px;color:var(--muted);background:#F8FAFC;
    border:1px solid var(--border);border-radius:8px;padding:8px 10px;margin-top:10px;max-height:130px;overflow:auto}
  details summary{cursor:pointer;color:var(--blue);font-size:12px;font-weight:550}
  .sep{height:1px;background:var(--border);margin:14px 0}
  .spinner{display:inline-block;width:13px;height:13px;border:2px solid #DBEAFE;border-top-color:var(--blue);
    border-radius:50%;animation:spin .7s linear infinite;vertical-align:-2px;margin-right:8px}
  @keyframes spin{to{transform:rotate(360deg)}}
  .tabsline{display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin-bottom:12px}
  .kv{display:grid;grid-template-columns:180px 1fr;gap:4px 12px;font-size:12.5px}
  .kv div:nth-child(odd){color:var(--muted)}
</style>
</head>
<body>
<header>
  <div>
    <div class="brand">CS <span>Generator</span> &middot; Rust</div>
    <div class="sub">engine humanizer 34 pola tell AI &middot; anti-kemiripan 6-gram</div>
  </div>
  <div style="margin-left:auto;display:flex;gap:16px;align-items:center;font-size:12px">
    <div><span class="dot" id="dot"></span><span id="statusText">menghubungi server...</span></div>
    <div class="muted">arsip: <b id="libCount">0</b></div>
    <div><button class="ghost" id="headKey" type="button" title="Buka tab Setelan buat isi API Key">key: server</button></div>
  </div>
</header>

<nav>
  <button class="active" data-tab="gen">Generator</button>
  <button data-tab="hum">Humanizer teks</button>
  <button data-tab="lib">Arsip cerita</button>
  <button data-tab="set">Setelan</button>
</nav>

<main>
  <!-- ================================================= GENERATOR -->
  <section class="tab active" id="tab-gen">
    <div class="grid">
      <div class="card">
        <h3>Data karakter</h3>
        <div class="row">
          <div><label>Nama IC</label><input id="f_name" placeholder="Marcus Delgado"></div>
          <div><label>Usia</label><input id="f_age" placeholder="24"></div>
        </div>
        <div class="row">
          <div><label>Tanggal lahir</label><input id="f_dob" placeholder="12 Maret 2002"></div>
          <div><label>Jenis kelamin</label>
            <select id="f_gender"><option>Laki-laki</option><option>Perempuan</option><option>Tidak disebutkan</option></select>
          </div>
        </div>
        <div class="row">
          <div><label>Tempat lahir</label><input id="f_pob" placeholder="Vinewood, Los Santos"></div>
          <div><label>Tinggal sekarang</label><input id="f_residence" placeholder="Idlewood, flat sewa"></div>
        </div>
        <label>Watak / arah hidup</label>
        <select id="f_vibe">
          <option value="good">Warga sipil jujur (good side)</option>
          <option value="neutral" selected>Abu-abu / bertahan hidup</option>
          <option value="bad">Keras, dekat pergaulan kriminal</option>
        </select>
        <label>Sifat</label><input id="f_traits" placeholder="pendiam, keras kepala, gampang curiga">
        <label>Ciri fisik</label><input id="f_physical" placeholder="185cm, bekas luka di pelipis, jaket kulit lusuh">
        <div class="row">
          <div><label>Pekerjaan / cita-cita</label><input id="f_job" placeholder="montir bengkel di Idlewood"></div>
          <div><label>Hobi</label><input id="f_hobby" placeholder="balapan liar, mancing"></div>
        </div>
        <div class="row">
          <div><label>Keluarga</label><input id="f_family" placeholder="ibu single parent, adik di kampung"></div>
          <div><label>Ekonomi</label><input id="f_economy" placeholder="pas-pasan, kadang gak makan siang"></div>
        </div>
        <label>Latar belakang / alur utama</label>
        <textarea id="f_plot" placeholder="Lahir di keluarga sederhana, ayah hilang setelah utang menumpuk. Sejak SMP ikut kerja serabutan..."></textarea>
        <label>Akhir cerita</label>
        <textarea id="f_ending" placeholder="Sekarang bertahan dengan bengkel kecil sendiri, masih dicari orang dari masa lalunya."></textarea>
        <label>Catatan tambahan (opsional)</label>
        <input id="f_extra" placeholder="misal: jangan pakai nama geng, cerita fokus ke bengkel">

        <div class="sep"></div>
        <h3>Output</h3>
        <div class="row3">
          <div><label>Bahasa</label>
            <select id="f_language"><option value="indonesian">Indonesia</option><option value="english">English</option><option value="italian">Italiano</option></select>
          </div>
          <div><label>Paragraf</label><input id="f_paragraphs" type="number" value="4" min="2" max="8"></div>
          <div><label>Target kata</label><input id="f_words" type="number" value="420" min="150" max="1000" step="10"></div>
        </div>
        <label>Sudut pandang / gaya narasi</label>
        <select id="f_style">
          <option value="narator-dingin">Narator dingin (orang ketiga, datar)</option>
          <option value="orang-pertama">Orang pertama (dia bercerita sendiri)</option>
          <option value="testimoni">Testimoni orang lain (tetangga / rekan)</option>
          <option value="reportase">Reportase wartawan / berkas laporan</option>
          <option value="fragmen">Fragmen memori tak urut waktu</option>
          <option value="catatan-harian">Catatan harian / surat tak terkirim</option>
        </select>
        <div class="sub" style="margin-top:6px">Struktur semua gaya sekarang ikut pola CS forum yang approved (Active Characters Jogjagamers): kronologis lurus dari lahir, masa kecil, titik balik, sampai keadaan sekarang. Dialog dan detail sensorik nggak lagi dipaksakan, karena contoh approved kebanyakan polos tanpa dialog. Orang pertama paling aman dipakai buat cerita yang alurnya sederhana.</div>
        <div class="row3">
          <div><label>Varian</label><input id="f_variants" type="number" value="1" min="1" max="4"></div>
          <div><label>Temperature</label><input id="f_temp" type="number" value="0.95" min="0" max="1.5" step="0.05"></div>
          <div><label>max_tokens</label><input id="f_maxtok" type="number" value="9000" min="2000" max="32000" step="500"></div>
        </div>
        <label>Model</label>
        <div style="display:flex;gap:8px">
          <select id="f_model" style="flex:1"><option value="">default server</option></select>
          <button class="ghost" id="btnLoadModels" type="button">muat daftar</button>
        </div>
        <div class="sub" id="modelNote" style="margin-top:6px">Model yang beda nulis gaya yang beda. Kalau hasilnya kelihatan seragam terus, ganti model dulu sebelum nyalahin prompt.</div>
        <label style="display:flex;align-items:center;gap:8px;margin-top:12px">
          <input type="checkbox" id="f_pass2" checked style="width:auto">
          <span style="color:var(--ink)">Pass 2: model merapikan draftnya sendiri sebelum rule engine (waktu jadi sekitar 2x)</span>
        </label>
        <label style="display:flex;align-items:center;gap:8px">
          <input type="checkbox" id="f_autosave" style="width:auto">
          <span style="color:var(--ink)">Simpan otomatis ke arsip setelah generate</span>
        </label>
        <div style="margin-top:14px;display:flex;gap:8px;flex-wrap:wrap">
          <button class="btn" id="btnGen">Generate CS</button>
          <button class="ghost" id="btnFill">Isi contoh</button>
        </div>
        <div class="log" id="genLog">belum ada aktivitas</div>
      </div>

      <div id="results">
        <div class="empty">Hasil cerita muncul di sini. Isi form di kiri lalu tekan <b>Generate CS</b>.</div>
      </div>
    </div>
  </section>

  <!-- ================================================= HUMANIZER -->
  <section class="tab" id="tab-hum">
    <div class="grid">
      <div class="card">
        <h3>Teks masuk</h3>
        <textarea id="h_in" style="min-height:320px" placeholder="Tempel CS hasil generate (atau dari mana pun) di sini..."></textarea>
        <div style="margin-top:12px;display:flex;gap:8px;flex-wrap:wrap">
          <button class="btn" id="btnHum">Humanize (rule engine)</button>
          <button class="ghost" id="btnScan">Scan tell saja</button>
          <button class="ghost" id="btnRewrite">Rewrite pakai model (perbaiki struktur)</button>
          <button class="ghost" id="btnClearH">Kosongkan</button>
        </div>
        <div class="log" id="humLog">rule engine jalan lokal, gak butuh kuota API</div>
      </div>
      <div>
        <div class="card" style="margin-bottom:16px">
          <h3>Hasil</h3>
          <div id="humReport"></div>
          <textarea id="h_out" style="min-height:280px;margin-top:10px" placeholder="hasil humanize muncul di sini"></textarea>
          <div style="margin-top:10px;display:flex;gap:8px;flex-wrap:wrap">
            <button class="ghost" id="btnCopyH">Copy</button>
            <button class="ghost" id="btnDlH">Unduh .txt</button>
            <button class="ghost" id="btnSimH">Cek kemiripan vs arsip</button>
          </div>
        </div>
        <div class="card">
          <h3>Daftar pola yang discan</h3>
          <div id="patternList" class="muted" style="font-size:12.5px">memuat...</div>
        </div>
      </div>
    </div>
  </section>

  <!-- ================================================= ARSIP -->
  <section class="tab" id="tab-lib">
    <div class="card">
      <h3>Arsip cerita tersimpan</h3>
      <div id="libList"></div>
      <div class="sep"></div>
      <h3>Cek kemiripan</h3>
      <div class="sub" style="margin-bottom:8px">Tempel satu cerita, engine hitung berapa persen 6-gram-nya sama dengan cerita di arsip. Di atas 25 persen artinya harus ditulis ulang bagian yang mirip.</div>
      <textarea id="sim_in" placeholder="Tempel cerita yang mau dicek..."></textarea>
      <div style="margin-top:10px"><button class="ghost" id="btnSim">Hitung kemiripan</button></div>
      <div id="simOut"></div>
    </div>
  </section>

  <!-- ================================================= SETELAN -->
  <section class="tab" id="tab-set">
    <div class="card">
      <h3>Kunci API kamu sendiri (dari browser)</h3>
      <div class="sub" style="margin-bottom:8px">Isi endpoint dan API Key di sini kalau mau pakai key sendiri, nggak usah utak-atik secret server. Key-nya cuma disimpan di <b>browser/device ini</b> (localStorage), dikirim per-request ke server ini lalu diteruskan ke provider kamu. Tidak disimpan di server, D1, arsip, atau git. Kosongkan semua kolom ini kalau mau pakai key server. Jangan isi di komputer/tempai bersama yaa.</div>
      <div class="row">
        <div><label>Jenis API</label>
          <select id="k_kind">
            <option value="openai">OpenAI-compatible (DeepSeek, Groq, OpenRouter, gateway)</option>
            <option value="anthropic">Anthropic / Claude</option>
            <option value="gemini">Gemini / Google AI Studio</option>
          </select>
        </div>
        <div><label>Model (opsional, kosongkan buat pakai pilihan di tab Generator)</label>
          <input id="k_model" placeholder="deepseek-chat" autocomplete="off" spellcheck="false">
        </div>
      </div>
      <label>Endpoint / Base URL</label>
      <input id="k_endpoint" placeholder="https://api.deepseek.com/v1" autocomplete="off" spellcheck="false">
      <div class="sub" id="k_hint" style="margin-top:4px"></div>
      <label>API Key</label>
      <input id="k_key" type="password" placeholder="tempel API key kamu di sini" autocomplete="off" spellcheck="false">
      <label style="display:flex;align-items:center;gap:8px">
        <input type="checkbox" id="k_show" style="width:auto">
        <span style="color:var(--ink)">tampilkan key yang diketik</span>
      </label>
      <div style="margin-top:10px;display:flex;gap:8px;flex-wrap:wrap">
        <button class="btn" id="btnKeySave" type="button">Simpan di browser ini</button>
        <button class="ghost" id="btnKeyTest" type="button">Tes koneksi</button>
        <button class="ghost" id="btnKeyClear" type="button">Hapus key dari browser</button>
      </div>
      <div class="sub" id="keyStatus" style="margin-top:8px"></div>
      <div id="keyResult" style="margin-top:8px"></div>
      <div class="sep"></div>
      <h3>Status server</h3>
      <div class="kv" id="cfgInfo"></div>
      <div class="sep"></div>
      <h3>Override model per request</h3>
      <div class="sub" style="margin-bottom:8px">Kosongkan kalau mau pakai model default dari config server. Isi salah satu id dari daftar bawah.</div>
      <input id="s_model" placeholder="gemini/gemini-3.8-flash">
      <div style="margin-top:10px;display:flex;gap:8px;flex-wrap:wrap">
        <button class="ghost" id="btnHealth">Refresh status</button>
        <button class="ghost" id="btnModels">Ambil daftar model</button>
        <button class="ghost" id="btnDiagnose">Diagnosa semua model</button>
      </div>
      <div id="diagOut" style="margin-top:10px"></div>
      <div id="modelsOut" style="margin-top:10px"></div>
      <div class="sep"></div>
      <h3>Catatan penting soal detektor</h3>
      <div class="sub">
        Skor di halaman ini mengukur kerapatan pola tell AI (daftar Wikipedia "Signs of AI writing" yang dipakai skill humanizer).
        Itu bukan hasil ZeroGPT atau GPTZero. Detektor AI tidak konsisten dan sering salah di dua arah, jadi tetap wajib kamu baca ulang
        dan tulis ulang bagian yang terasa generik sebelum submit ke admin JGRP.
      </div>
    </div>
  </section>
</main>

<script>
const $ = (id) => document.getElementById(id);
let LAST = null;
const currentModel = () => ((($('f_model') && $('f_model').value) || ($('s_model') && $('s_model').value) || '')).trim();

/* ---------------------------------------------------------- kunci API browser (BYOK) */
const BYOK_KEY = 'cs_byok_v1';
function byokFields() {
  const g = (id) => { const e = $(id); return e ? e.value.trim() : ''; };
  return { byokEndpoint: g('k_endpoint'), byokKey: g('k_key'), byokKind: g('k_kind') || 'openai', byokModel: g('k_model') };
}
function hasByokInput(f) { f = f || byokFields(); return !!(f.byokKey || f.byokEndpoint || f.byokModel); }
function withByok(body) { const f = byokFields(); if (hasByokInput(f)) Object.assign(body, f); return body; }
function savedByok() { try { return JSON.parse(localStorage.getItem(BYOK_KEY) || '{}') || {}; } catch (e) { return {}; } }
function refreshKeyStatus() {
  const f = byokFields();
  const sv = savedByok();
  const same = f.byokKey && f.byokKey === (sv.byokKey || '') && f.byokEndpoint === (sv.byokEndpoint || '') &&
    f.byokKind === (sv.byokKind || 'openai') && f.byokModel === (sv.byokModel || '');
  let msg, head;
  if (f.byokKey && same) { msg = 'key browser aktif dan tersimpan di browser ini. generate, rewrite, ambil model, dan diagnosa pakai key ini.'; head = 'key: browser'; }
  else if (f.byokKey) { msg = 'key terisi tapi belum disimpan ke browser. tetap dipakai buat request sekarang, klik Simpan biar nggak hilang pas halaman di-refresh.'; head = 'key: browser (belum disimpan)'; }
  else if (sv.byokKey) { msg = 'ada key tersimpan di browser ini, tapi kolom API Key lagi kosong. isi lagi atau klik Hapus key dari browser.'; head = 'key: server'; }
  else { msg = 'belum ada key browser, generate pakai key server (secret Worker / cs.env).'; head = 'key: server'; }
  if ($('keyStatus')) $('keyStatus').textContent = msg;
  if ($('headKey')) $('headKey').textContent = head;
}
function updateKindHint() {
  const kind = ($('k_kind') && $('k_kind').value) || 'openai';
  const conf = {
    openai: ['https://api.deepseek.com/v1', 'deepseek-chat', 'base URL saja, tanpa /chat/completions. contoh: DeepSeek https://api.deepseek.com/v1, OpenRouter https://openrouter.ai/api/v1, gateway https://std.ai.id/v1'],
    anthropic: ['https://api.anthropic.com', 'claude-sonnet-4-5', 'Claude langsung ke Anthropic, endpoint tanpa /v1/messages.'],
    gemini: ['https://generativelanguage.googleapis.com', 'gemini-2.5-flash', 'Gemini langsung, key dari Google AI Studio.']
  }[kind] || [];
  if ($('k_endpoint')) $('k_endpoint').placeholder = conf[0] || '';
  if ($('k_model')) $('k_model').placeholder = conf[1] || '';
  if ($('k_hint')) $('k_hint').textContent = conf[2] || '';
}
function fillKeyFields() {
  const sv = savedByok();
  if (sv.byokEndpoint) $('k_endpoint').value = sv.byokEndpoint;
  if (sv.byokKey) $('k_key').value = sv.byokKey;
  if (sv.byokModel) $('k_model').value = sv.byokModel;
  if (sv.byokKind) $('k_kind').value = sv.byokKind;
  updateKindHint();
  refreshKeyStatus();
}

async function loadModelList() {
  const sel = $('f_model');
  if (!sel) return;
  const out = hasByokInput() ? await post('/api/models', byokFields()) : await (await fetch('/api/models')).json();
  const note = $('modelNote');
  if (!out.ok) {
    const srcErr = (out.sources && out.sources[0] && out.sources[0].error) || '';
    note.textContent = 'gagal ambil daftar model: ' + (out.error || srcErr || 'endpoint/key belum jalan');
    return;
  }
  const cur = sel.value;
  sel.innerHTML = '<option value="">default server</option>';
  out.models.forEach(m => {
    const o = document.createElement('option');
    o.value = m; o.textContent = m;
    sel.appendChild(o);
  });
  sel.value = cur;
  note.textContent = out.models.length + ' model tersedia dari gateway. Ganti kalau hasilnya terasa seragam.';
}

/* ---------------------------------------------------------- tab nav */
document.querySelectorAll('nav button').forEach(b => {
  b.onclick = () => {
    document.querySelectorAll('nav button').forEach(x => x.classList.remove('active'));
    document.querySelectorAll('.tab').forEach(x => x.classList.remove('active'));
    b.classList.add('active');
    $('tab-' + b.dataset.tab).classList.add('active');
    if (b.dataset.tab === 'lib') loadLib();
    if (b.dataset.tab === 'hum') loadPatterns();
    if (b.dataset.tab === 'set') loadHealth();
  };
});

/* ---------------------------------------------------------- helpers */
function el(tag, cls, txt) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (txt !== undefined) e.textContent = txt;
  return e;
}
function log(id, msg) {
  const box = $(id);
  const t = new Date().toLocaleTimeString('id-ID');
  box.textContent += '\n[' + t + '] ' + msg;
  box.scrollTop = box.scrollHeight;
}
async function post(path, body) {
  const r = await fetch(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body)
  });
  return await r.json();
}
function fmtMs(ms) { return ms < 1000 ? ms + ' ms' : (ms / 1000).toFixed(1) + ' s'; }
function scoreChip(score) {
  const c = el('span', 'chip' + (score >= 85 ? ' good' : score >= 65 ? '' : ' bad'), 'skor ' + score);
  return c;
}
function download(name, text) {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([text], { type: 'text/plain;charset=utf-8' }));
  a.download = name;
  a.click();
  URL.revokeObjectURL(a.href);
}
async function copyText(text, btn) {
  try {
    await navigator.clipboard.writeText(text);
    const old = btn.textContent;
    btn.textContent = 'tersalin';
    setTimeout(() => btn.textContent = old, 1200);
  } catch (e) { btn.textContent = 'gagal copy'; }
}

/* ---------------------------------------------------------- health */
async function loadHealth() {
  try {
    const h = await (await fetch('/api/health')).json();
    $('dot').className = 'dot on';
    $('statusText').textContent = h.model + ' (' + h.fallbacks.length + ' fallback)';
    $('libCount').textContent = h.library;
    const kv = $('cfgInfo');
    kv.innerHTML = '';
    const rows = [
      ['versi server', 'v' + h.version],
      ['endpoint', h.endpoint],
      ['model utama', h.model],
      ['fallback', (h.fallbacks || []).join(', ') || '-'],
      ['folder arsip', h.data_dir],
      ['cerita tersimpan', h.library]
    ];
    rows.forEach(r => { kv.appendChild(el('div', '', r[0])); kv.appendChild(el('div', 'mono', String(r[1]))); });
  } catch (e) {
    $('dot').className = 'dot off';
    $('statusText').textContent = 'server tidak merespons';
  }
}

/* ---------------------------------------------------------- generate */
function collect() {
  const body = {};
  ['name','age','dob','pob','gender','job','vibe','language','style','plot','ending',
   'traits','physical','hobby','residence','family','economy','extra'].forEach(k => {
    body[k] = ($('f_' + k).value || '').trim();
  });
  body.paragraphs = parseInt($('f_paragraphs').value) || 4;
  body.words = parseInt($('f_words').value) || 420;
  body.variants = parseInt($('f_variants').value) || 1;
  body.temperature = parseFloat($('f_temp').value);
  body.max_tokens = parseInt($('f_maxtok').value) || 9000;
  body.pass2 = $('f_pass2').checked;
  const m = currentModel();
  if (m) body.model = m;
  return withByok(body);
}

$('btnGen').onclick = async () => {
  const body = collect();
  if (!body.name) { log('genLog', 'nama IC masih kosong, minimal isi itu'); return; }
  $('btnGen').disabled = true;
  $('genLog').textContent = 'mulai generate ' + body.variants + ' varian, ' + body.words + ' kata, gaya ' + body.style;
  log('genLog', 'ngirim ke ' + (currentModel() || 'model default') + ', bisa 15-60 detik');
  const t0 = Date.now();
  const tick = setInterval(() => {
    $('btnGen').innerHTML = '<span class="spinner"></span>' + ((Date.now() - t0) / 1000).toFixed(0) + ' s';
  }, 500);
  $('results').innerHTML = '<div class="empty"><span class="spinner"></span> model sedang menulis, tunggu sampai selesai</div>';
  try {
    const out = await post('/api/generate', body);
    clearInterval(tick);
    $('btnGen').textContent = 'Generate CS';
    $('btnGen').disabled = false;
    if (!out.ok) {
      log('genLog', 'gagal: ' + out.error);
      $('results').innerHTML = '<div class="err">' + escapeHtml(out.error) + '</div>';
      return;
    }
    (out.errors || []).forEach(e => log('genLog', 'catatan: ' + e));
    LAST = out.results;
    renderResults(out.results);
    log('genLog', 'selesai, ' + out.results.length + ' varian siap');
    loadHealth();
    if ($('f_autosave').checked) out.results.forEach(r => saveStory(r, true));
  } catch (e) {
    clearInterval(tick);
    $('btnGen').textContent = 'Generate CS';
    $('btnGen').disabled = false;
    $('results').innerHTML = '<div class="err">' + escapeHtml(String(e)) + '</div>';
  }
};

function escapeHtml(s) {
  return String(s).replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
}

function tellTable(rep, title) {
  const wrap = el('div');
  wrap.appendChild(el('div', 'sub', title));
  if (!rep.tells.length) {
    const ok = el('div', 'chip good', 'tidak ada tell terdeteksi');
    wrap.appendChild(ok);
    return wrap;
  }
  const t = el('table');
  const head = el('tr');
  ['#', 'pola', 'grup', 'jml', 'saran'].forEach(h => head.appendChild(el('th', '', h)));
  t.appendChild(head);
  rep.tells.forEach(x => {
    const tr = el('tr');
    tr.appendChild(el('td', 'mono', String(x.id)));
    const tdName = el('td');
    tdName.appendChild(el('b', '', x.name));
    if (x.samples && x.samples.length) {
      const d = el('details');
      d.appendChild(el('summary', '', 'lihat contoh'));
      x.samples.forEach(s => d.appendChild(el('div', 'mono muted', s)));
      tdName.appendChild(d);
    }
    tr.appendChild(tdName);
    tr.appendChild(el('td', 'muted', x.group));
    tr.appendChild(el('td', 'mono', String(x.count)));
    tr.appendChild(el('td', 'muted', x.fix));
    t.appendChild(tr);
  });
  wrap.appendChild(t);
  return wrap;
}

function renderResults(results) {
  const box = $('results');
  box.innerHTML = '';
  results.forEach((r, idx) => {
    const card = el('div', 'card');
    card.style.marginBottom = '16px';
    const head = el('div', 'tabsline');
    head.appendChild(el('b', '', 'Varian ' + r.variant + (r.title ? ' - ' + r.title : '')));
    const chips = el('div', 'chips');
    chips.appendChild(el('span', 'chip', r.after.words + ' kata'));
    chips.appendChild(el('span', 'chip gray', r.after.paragraphs + ' paragraf'));
    chips.appendChild(el('span', 'chip gray', 'skor ' + r.before.score + ' -> ' + r.after.score));
    const tellDrop = r.before.tell_total - r.after.tell_total;
    chips.appendChild(el('span', 'chip ' + (tellDrop > 0 ? 'good' : 'gray'), 'tell ' + r.before.tell_total + ' -> ' + r.after.tell_total));
    chips.appendChild(el('span', 'chip ' + (r.similarity > 25 ? 'bad' : 'gray'), 'mirip arsip ' + r.similarity.toFixed(1) + '%'));
    chips.appendChild(el('span', 'chip gray', fmtMs(r.ms)));
    head.appendChild(chips);
    card.appendChild(head);

    const story = el('div', 'story', r.story);
    card.appendChild(story);

    const btns = el('div', 'tabsline');
    btns.style.marginTop = '12px';
    const bCopy = el('button', 'ghost', 'Copy cerita');
    bCopy.onclick = () => copyText(r.story, bCopy);
    const bDl = el('button', 'ghost', 'Unduh .txt');
    bDl.onclick = () => download('cs-' + r.title.replace(/[^a-z0-9]+/gi, '-').toLowerCase() + '.txt', r.story);
    const bSave = el('button', 'ghost', 'Simpan ke arsip');
    bSave.onclick = () => saveStory(r, false);
    const bRaw = el('button', 'ghost', 'Lihat teks mentah model');
    const raw = el('textarea');
    raw.style.display = 'none';
    raw.style.marginTop = '10px';
    raw.value = r.raw;
    bRaw.onclick = () => { raw.style.display = raw.style.display === 'none' ? 'block' : 'none'; };
    const bSim = el('button', 'ghost', 'Cek kemiripan ulang');
    bSim.onclick = () => checkSim(r.story, btns);
    const bDrop = el('button', 'ghost', 'Buang');
    bDrop.onclick = () => card.remove();
    [bCopy, bDl, bSave, bSim, bRaw, bDrop].forEach(b => btns.appendChild(b));
    card.appendChild(btns);
    card.appendChild(raw);

    if (r.similarity > 25) {
      card.appendChild(el('div', 'note', 'Kemiripan ' + r.similarity.toFixed(1) + '% dengan arsip "' + (r.similar_to || '-') +
        '". Di atas 25% sebaiknya ganti beberapa paragraf atau pakai gaya narasi lain.'));
    }
    (r.after.notes || []).forEach(n => card.appendChild(el('div', 'note', n)));

    const det = el('details');
    det.style.marginTop = '12px';
    det.appendChild(el('summary', '', 'Laporan tell AI (sebelum vs sesudah)'));
    det.appendChild(el('div', 'sep', ''));
    det.appendChild(tellTable(r.before, 'Sebelum humanize'));
    det.appendChild(el('div', 'sep', ''));
    det.appendChild(tellTable(r.after, 'Sesudah humanize'));
    if (r.edits && r.edits.length) {
      det.appendChild(el('div', 'sep', ''));
      const et = el('table');
      const h = el('tr');
      ['frasa / pola yang diedit', 'kali'].forEach(x => h.appendChild(el('th', '', x)));
      et.appendChild(h);
      r.edits.forEach(e => {
        const tr = el('tr');
        tr.appendChild(el('td', 'mono', e.label));
        tr.appendChild(el('td', 'mono', String(e.count)));
        et.appendChild(tr);
      });
      det.appendChild(el('b', '', 'Edit mekanis yang diterapkan'));
      det.appendChild(et);
    }
    det.appendChild(el('div', 'mono muted', 'model: ' + r.model + ' | rata-rata kalimat ' +
      r.after.avg_sentence_words + ' kata | burstiness ' + r.after.burstiness + ' | TTR ' + r.after.type_token));
    card.appendChild(det);
    box.appendChild(card);
  });
}

async function saveStory(r, silent) {
  const out = await post('/api/save', {
    title: r.title, text: r.story, score: r.after.score, model: r.model
  });
  if (out.ok) {
    log('genLog', silent ? 'tersimpan otomatis: ' + r.title : 'disimpan ke arsip: ' + r.title);
    loadHealth();
  } else {
    log('genLog', 'gagal simpan: ' + out.error);
  }
}

async function checkSim(text, mount) {
  const out = await post('/api/similarity', { text: text });
  if (!out.ok) return;
  const box = el('div');
  box.appendChild(el('div', 'sub', 'Kemiripan 6-gram dengan arsip:'));
  out.rows.slice(0, 8).forEach(row => {
    const line = el('div', 'mono', (row.similarity + '%').padEnd(8, ' ') + '  ' + row.label);
    line.style.color = row.similarity > 25 ? 'var(--bad)' : 'var(--muted)';
    box.appendChild(line);
  });
  if (!out.rows.length) box.appendChild(el('div', 'muted', 'arsip masih kosong'));
  mount.parentElement.appendChild(box);
}

/* ---------------------------------------------------------- humanizer tab */
$('btnHum').onclick = async () => {
  const text = $('h_in').value.trim();
  if (!text) { log('humLog', 'teksnya masih kosong'); return; }
  $('btnHum').disabled = true;
  const out = await post('/api/humanize', { text: text });
  $('btnHum').disabled = false;
  if (!out.ok) { log('humLog', 'gagal: ' + (out.error || 'tidak diketahui')); return; }
  $('h_out').value = out.story;
  renderHumReport(out);
  log('humLog', 'humanize lokal selesai, skor ' + out.before.score + ' -> ' + out.after.score);
};

$('btnScan').onclick = async () => {
  const text = $('h_in').value.trim();
  if (!text) { log('humLog', 'teksnya masih kosong'); return; }
  const out = await post('/api/scan', { text: text });
  if (!out.ok) { log('humLog', 'gagal scan'); return; }
  renderHumReport({ before: out.report, after: out.report, edits: [], story: '' });
  log('humLog', 'scan selesai, ' + out.report.tell_total + ' tell ketemu, skor ' + out.report.score);
};

$('btnRewrite').onclick = async () => {
  const text = $('h_in').value.trim();
  if (!text) { log('humLog', 'teksnya masih kosong'); return; }
  $('btnRewrite').disabled = true;
  log('humLog', 'kirim ke model untuk di-rewrite, tunggu...');
  const body = { text: text };
  const m = currentModel();
  if (m) body.model = m;
  const out = await post('/api/rewrite', withByok(body));
  $('btnRewrite').disabled = false;
  if (!out.ok) { log('humLog', 'gagal: ' + out.error); return; }
  $('h_out').value = out.story;
  renderHumReport(out);
  log('humLog', 'rewrite model selesai (' + out.model + '), skor ' + out.before.score + ' -> ' + out.after.score);
};

$('btnClearH').onclick = () => { $('h_in').value = ''; $('h_out').value = ''; $('humReport').innerHTML = ''; };
$('btnCopyH').onclick = (e) => copyText($('h_out').value, e.target);
$('btnDlH').onclick = () => download('humanized.txt', $('h_out').value);
$('btnSimH').onclick = () => checkSim($('h_out').value || $('h_in').value, $('humReport'));

function renderHumReport(out) {
  const box = $('humReport');
  box.innerHTML = '';
  const chips = el('div', 'chips');
  chips.appendChild(el('span', 'chip', out.after.words + ' kata'));
  chips.appendChild(el('span', 'chip gray', 'skor ' + out.before.score + ' -> ' + out.after.score));
  chips.appendChild(el('span', 'chip ' + (out.after.tell_total < out.before.tell_total ? 'good' : 'gray'),
    'tell ' + out.before.tell_total + ' -> ' + out.after.tell_total));
  chips.appendChild(el('span', 'chip gray', 'burstiness ' + out.after.burstiness));
  chips.appendChild(el('span', 'chip gray', 'TTR ' + out.after.type_token));
  box.appendChild(chips);
  (out.after.notes || []).forEach(n => box.appendChild(el('div', 'note', n)));
  box.appendChild(el('div', 'sep', ''));
  box.appendChild(tellTable(out.after, 'Tell yang masih ada di hasil akhir'));
  if (out.edits && out.edits.length) {
    const et = el('table');
    const h = el('tr');
    ['diedit otomatis', 'kali'].forEach(x => h.appendChild(el('th', '', x)));
    et.appendChild(h);
    out.edits.forEach(e => {
      const tr = el('tr');
      tr.appendChild(el('td', 'mono', e.label));
      tr.appendChild(el('td', 'mono', String(e.count)));
      et.appendChild(tr);
    });
    box.appendChild(el('div', 'sep', ''));
    box.appendChild(el('b', '', 'Edit mekanis'));
    box.appendChild(et);
  }
}

async function loadPatterns() {
  if ($('patternList').dataset.done) return;
  // daftar pola diambil dari hasil scan kosong supaya tidak perlu endpoint baru
  const out = await post('/api/scan', { text: 'x' });
  const meta = [
    [1, 'Kontras not X but Y'], [2, 'Penutup mic-drop'], [3, 'Kalimat bijak kosong'],
    [4, 'Run-up sebelum poin'], [5, 'Berdebat tanpa lawan'], [6, 'Triad dipaksa'],
    [7, 'Pembuka kalimat berulang'], [8, 'Em dash'], [9, 'Qualifier bertumpuk'],
    [10, 'Hyphen berlebihan'], [11, 'Pasif / tanpa subjek'], [12, 'Kosakata AI'],
    [13, 'Signifikansi digelembungkan'], [14, 'Koneksi kabur'], [15, 'Frasa -ing dangkal'],
    [16, 'Bahasa jualan'], [17, 'Otoritas pinjaman'], [18, 'Hindari adalah/has'],
    [19, 'Bold hiasan'], [20, 'Heading / emoji'], [21, 'Kutip keriting'],
    [22, 'Sisa chatbot'], [23, 'Disclaimer batas pengetahuan'], [24, 'Heading diulang'],
    [25, 'Nulis tentang dokumen'], [26, 'Penjelasan ulang'], [27, 'Trope otoritas'],
    [28, 'Signposting'], [29, 'Paragraf pembuka mengulang heading'], [30, 'Metafora paksa'],
    [31, 'Fragmentasi dramatis'], [32, 'Pertanyaan retoris dijawab'], [33, 'Tic pembuka kalimat'],
    [34, 'Penutup menenangkan'], [35, 'Klise khas CS JGRP'], [36, 'Pertanyaan retoris'],
    [37, 'Tanpa dialog sama sekali'], [38, 'Paragraf inventaris'], [39, 'Kalimat kepanjangan'],
    [40, 'Paragraf dibuka penanda waktu'], [41, 'Ritme kalimat seragam'], [42, 'Variasi kata rendah']
  ];
  const box = $('patternList');
  box.innerHTML = '';
  box.appendChild(el('div', 'sub', '34 pola dari skill humanizer, plus 8 tambahan khusus CS JGRP. Yang bertanda * diedit otomatis oleh rule engine, sisanya cuma dilaporkan karena butuh keputusanmu.'));
  const auto = new Set([2, 8, 10, 12, 13, 16, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 32, 33, 34, 35, 39]);
  meta.forEach(m => {
    const line = el('div', 'mono', (auto.has(m[0]) ? '* ' : '  ') + String(m[0]).padStart(2, '0') + '  ' + m[1]);
    line.style.color = auto.has(m[0]) ? 'var(--ink)' : 'var(--muted)';
    box.appendChild(line);
  });
  box.dataset.done = '1';
}

/* ---------------------------------------------------------- arsip */
async function loadLib() {
  const out = await (await fetch('/api/library')).json();
  const box = $('libList');
  box.innerHTML = '';
  if (!out.items || !out.items.length) {
    box.appendChild(el('div', 'muted', 'arsip masih kosong. Simpan cerita dari tab Generator.'));
    return;
  }
  const t = el('table');
  const h = el('tr');
  ['judul', 'kata', 'skor', 'dibuat', 'model', ''].forEach(x => h.appendChild(el('th', '', x)));
  t.appendChild(h);
  out.items.forEach(it => {
    const tr = el('tr');
    tr.appendChild(el('td', '', it.title));
    tr.appendChild(el('td', 'mono', String(it.words)));
    tr.appendChild(el('td', 'mono', String(it.score)));
    tr.appendChild(el('td', 'mono', it.created_ms ? new Date(Number(it.created_ms)).toLocaleString('id-ID') : '-'));
    tr.appendChild(el('td', 'mono muted', it.model || '-'));
    const td = el('td');
    const bOpen = el('button', 'ghost', 'buka');
    bOpen.onclick = async () => {
      const g = await post('/api/library/get', { id: it.id });
      if (g.ok) { $('sim_in').value = g.item.text; $('h_in').value = g.item.text; $('h_out').value = ''; }
    };
    const bDel = el('button', 'ghost', 'hapus');
    bDel.onclick = async () => {
      await post('/api/delete', { id: it.id });
      loadLib(); loadHealth();
    };
    td.appendChild(bOpen); td.appendChild(bDel);
    tr.appendChild(td);
    t.appendChild(tr);
  });
  box.appendChild(t);
}

$('btnSim').onclick = async () => {
  const text = $('sim_in').value.trim();
  if (!text) return;
  const out = await post('/api/similarity', { text: text });
  const box = $('simOut');
  box.innerHTML = '';
  if (!out.ok) { box.appendChild(el('div', 'err', out.error)); return; }
  if (!out.rows.length) { box.appendChild(el('div', 'muted', 'arsip kosong, tidak ada pembanding')); return; }
  const t = el('table');
  const h = el('tr');
  ['pembanding', 'kemiripan 6-gram'].forEach(x => h.appendChild(el('th', '', x)));
  t.appendChild(h);
  out.rows.forEach(r => {
    const tr = el('tr');
    tr.appendChild(el('td', '', r.label));
    const td = el('td', 'mono', r.similarity.toFixed(1) + '%');
    td.style.color = r.similarity > 25 ? 'var(--bad)' : 'var(--muted)';
    tr.appendChild(td);
    t.appendChild(tr);
  });
  box.appendChild(t);
};

/* ---------------------------------------------------------- setelan */
$('btnKeySave').onclick = () => {
  const f = byokFields();
  const box = $('keyResult'); box.innerHTML = '';
  if (!f.byokKey) { box.appendChild(el('div', 'err', 'API Key masih kosong, belum ada yang disimpan.')); return; }
  localStorage.setItem(BYOK_KEY, JSON.stringify(f));
  refreshKeyStatus();
  box.appendChild(el('div', 'chip good', 'tersimpan di browser ini saja, bukan di server'));
};
$('btnKeyClear').onclick = () => {
  localStorage.removeItem(BYOK_KEY);
  ['k_endpoint', 'k_key', 'k_model'].forEach(id => { $(id).value = ''; });
  refreshKeyStatus();
  const box = $('keyResult'); box.innerHTML = '';
  box.appendChild(el('div', 'chip gray', 'key browser dihapus, generate balik pakai key server'));
};
$('btnKeyTest').onclick = async () => {
  const box = $('keyResult'); box.innerHTML = '';
  box.innerHTML = '<div class="sub"><span class="spinner"></span> ngetes endpoint + key ini...</div>';
  const out = await post('/api/diagnose', withByok({}));
  box.innerHTML = '';
  if (!out.ok && out.error) { box.appendChild(el('div', 'err', out.error)); return; }
  box.appendChild(el('div', out.ok ? 'chip good' : 'chip bad', out.summary || 'tidak ada hasil'));
  (out.rows || []).forEach(r => {
    box.appendChild(el('div', 'mono muted', r.model + ' [' + r.provider + '] HTTP ' + r.status + ' ' + r.verdict + ' - ' + r.hint));
  });
};
$('k_show').onchange = () => { $('k_key').type = $('k_show').checked ? 'text' : 'password'; };
$('k_kind').onchange = () => { updateKindHint(); refreshKeyStatus(); };
['k_endpoint', 'k_key', 'k_model'].forEach(id => { $(id).oninput = refreshKeyStatus; });
$('headKey').onclick = () => document.querySelector('nav button[data-tab="set"]').click();
$('btnHealth').onclick = loadHealth;
$('btnDiagnose').onclick = async () => {
  const box = $('diagOut');
  box.innerHTML = '<div class="sub"><span class="spinner"></span> ngetes satu per satu model di fallback chain, bisa 1-2 menit</div>';
  const out = await post('/api/diagnose', withByok({}));
  box.innerHTML = '';
  box.appendChild(el('div', out.ok ? 'chip good' : 'chip bad', out.summary));
  const t = el('table');
  const h = el('tr');
  ['model', 'status', 'kondisi', 'yang harus dilakukan'].forEach(x => h.appendChild(el('th', '', x)));
  t.appendChild(h);
  (out.rows || []).forEach(r => {
    const tr = el('tr');
    tr.appendChild(el('td', 'mono', r.model));
    tr.appendChild(el('td', 'mono', String(r.status)));
    const v = el('td', '', r.verdict);
    v.style.color = r.verdict === 'ok' ? 'var(--ok)' : 'var(--bad)';
    v.style.fontWeight = '600';
    tr.appendChild(v);
    tr.appendChild(el('td', 'muted', r.hint));
    t.appendChild(tr);
  });
  box.appendChild(t);
  const det = el('details');
  det.appendChild(el('summary', '', 'lihat body mentah dari gateway'));
  (out.rows || []).forEach(r => det.appendChild(el('div', 'mono muted', r.model + ' -> ' + r.detail)));
  box.appendChild(det);
};
$('btnModels').onclick = async () => {
  $('modelsOut').textContent = 'mengambil daftar model...';
  const out = await post('/api/models', withByok({}));
  const box = $('modelsOut');
  box.innerHTML = '';
  if (!out.ok) { box.appendChild(el('div', 'err', out.error)); return; }
  box.appendChild(el('div', 'sub', out.models.length + ' model tersedia. Klik untuk pasang sebagai override.'));
  const wrap = el('div', 'chips');
  out.models.slice(0, 120).forEach(m => {
    const b = el('button', 'ghost', m);
    b.onclick = () => { $('s_model').value = m; if ($('f_model')) $('f_model').value = m; box.appendChild(el('div', 'muted', 'override dipasang: ' + m)); };
    wrap.appendChild(b);
  });
  box.appendChild(wrap);
};

/* ---------------------------------------------------------- contoh */
$('btnFill').onclick = () => {
  const v = {
    name: 'Marcus Delgado', age: '24', dob: '12 Maret 2002', gender: 'Laki-laki',
    pob: 'Vinewood, Los Santos', residence: 'Idlewood, flat sewa di atas toko',
    job: 'montir bengkel di Idlewood', hobby: 'balapan liar, mancing di pelabuhan',
    traits: 'pendiam, keras kepala, gampang curiga sama orang baru',
    physical: '185 cm, bekas luka bakar di lengan kiri, jaket kulit lusuh',
    family: 'ibu single parent, adik di kampung', economy: 'pas-pasan, kadang cuma makan sekali sehari',
    plot: 'Lahir di keluarga sederhana. Ayah hilang setelah utang menumpuk dan rumah digadaikan. Sejak SMP ikut kerja serabutan di bengkel, belajar mesin dari pemilik bengkel yang keras. Pernah kena razia dan dipenjara tiga bulan karena ikut balapan liar. Setelah keluar, dia pindah ke Idlewood buat mulai dari nol.',
    ending: 'Sekarang buka bengkel kecil sendiri, masih dicari orang dari masa lalunya soal utang yang belum lunas.',
    extra: 'jangan pakai nama geng, fokus cerita di bengkel'
  };
  Object.keys(v).forEach(k => { if ($('f_' + k)) $('f_' + k).value = v[k]; });
  log('genLog', 'contoh data terisi, tekan Generate CS');
};

$('btnLoadModels').onclick = loadModelList;

fillKeyFields();
loadHealth();
loadModelList();
</script>
</body>
</html>
"##;
