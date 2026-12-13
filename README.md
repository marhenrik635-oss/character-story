# cs-rs — Character Story Generator (Rust)

Versi baru dari `cs.vitalwounds.my.id`. Server lokal satu binary, tanpa Node, tanpa Vercel,
tanpa build frontend. Jalan di `http://127.0.0.1:8787`.

> Dokumentasi untuk agent / sesi berikutnya ada di **`MEMORY.md`** (status terakhir, riwayat,
> arsitektur, jebakan, dan cara melanjutkan). Baca itu dulu sebelum mengubah kode.

## Isi

| Bagian | File | Fungsi |
|---|---|---|
| HTTP server + API (lokal) | `src/main.rs` | `tiny_http` + `ureq`, model fallback, arsip JSONL, cek kemiripan 6-gram |
| Cloudflare Worker | `src/cf.rs` | fetch handler + D1, engine yang sama, target wasm32 |
| Engine humanizer | `src/humanize.rs` | 34 pola tell AI dari skill humanizer + 2 tambahan klise CS JGRP |
| Prompt | `src/prompt.rs` | system prompt anti-tell, 6 preset gaya narasi, seed detail wajib |
| Provider multi-API | `src/providers.rs` | adapter OpenAI/Anthropic/Gemini, dipakai native dan Worker |
| UI | `src/ui.rs` | satu halaman HTML/CSS/JS, tema putih-biru, di-embed ke binary |
| Deploy Worker | `wrangler.toml`, `migrations/` | binding D1 `cs-library`, build pakai worker-build |
| Latihan gaya forum | `TRAINING_JGRP.md` | pola CS approved Jogjagamers (Active Characters) yang dipakai prompt |

## Jalanin

```
cd D:\character-story-rs
cargo build --release
cp target/release/cs-rs.exe ./cs-rs.exe
./cs-rs.exe
```

## Jalanin di Cloudflare Worker (serverless, tanpa VPS)

Kode yang sama juga terbuild jadi Worker Rust (`src/cf.rs`, target
`wasm32-unknown-unknown`), dengan arsip cerita di D1, bukan `library.jsonl`.
Binary lokal tetap jalan seperti sebelumnya.

```
rustup target add wasm32-unknown-unknown
cargo install worker-build
npx wrangler login
npx wrangler d1 create cs-library
npx wrangler d1 migrations apply cs-library --remote
npx wrangler secret put CS_API_KEY
npx wrangler secret put CS_ENDPOINT
npx wrangler deploy
```

Live: https://character-story.vitalwounds.workers.dev

Penting: Worker jalan di edge Cloudflare, jadi dia **tidak bisa** mencapai
`http://127.0.0.1:20128/v1` di laptop. `CS_ENDPOINT` harus URL publik
(gateway yang online, atau endpoint provider langsung). Tanpa secret itu,
UI, humanize, scan, dan arsip D1 tetap jalan, tapi generate membalas
"belum punya key". Provider tambahan bisa diisi lewat secret
`CS_PROVIDERS_JSON` dengan format yang sama seperti `providers.json`.
Untuk tes lokal, salin `.dev.vars.example` jadi `.dev.vars`, isi endpoint
`http://127.0.0.1:20128/v1` dan key 9Router lokal, lalu `npx wrangler dev --local`.

### Kunci API dari website (BYOK)

Di tab **Setelan** ada kolom Jenis API, Endpoint/Base URL, API Key, dan Model.
Key yang diisi di situ cuma disimpan di `localStorage` browser itu sendiri,
dikirim per-request (`byokEndpoint`, `byokKey`, `byokKind`, `byokModel`) ke
Worker/binary, lalu diteruskan ke provider. Server tidak menyimpan key itu di
D1, arsip, atau log, jadi generate online jalan tanpa `wrangler secret put`.
Saat kolom BYOK terisi, server cuma mencoba satu model BYOK itu (fallback
chain server dimatikan), supaya key tidak nyasar ke endpoint lain. Endpoint
wajib `https://`, kecuali `http://127.0.0.1`/`localhost` buat binary lokal.
Kosongkan semua kolom BYOK buat balik ke secret server (`CS_ENDPOINT` /
`CS_API_KEY`). Tombol **Tes koneksi** memanggil `POST /api/diagnose` dengan
key browser yang sama.

Config dibaca dari `cs.env` (endpoint, token, model, fallback, port, folder arsip) atau
environment variable dengan nama sama. Prioritas: env > `cs.env` > default di binary.
Mulai dari `cs.env.example`: salin jadi `cs.env`, lalu isi `CS_ENDPOINT` dan `CS_API_KEY`.

> Endpoint, token, dan model **tidak** ditanam di binary. Repo ini publik, jadi nilai
> default apa pun akan terbaca siapa pun yang mengunduh versi rilis. Yang kosong akan
> muncul sebagai pesan "belum punya key", bukan diam-diam memakai akun orang lain.

## Provider opsional (Gemini, Claude, DeepSeek, Groq, dll)

Selain satu endpoint utama, cs-rs bisa memanggil beberapa API sekaligus. Salin
`providers.example.json` jadi `providers.json` (sudah di-gitignore), lalu isi key-nya.

```json
{
  "chain": ["gemini@gemini-2.5-flash", "claude@claude-sonnet-4-5"],
  "providers": {
    "gemini":  { "kind": "gemini",    "keyEnv": "GEMINI_API_KEY" },
    "claude":  { "kind": "anthropic", "keyEnv": "ANTHROPIC_API_KEY" },
    "deepseek":{ "kind": "openai", "endpoint": "https://api.deepseek.com/v1",
                 "keyEnv": "DEEPSEEK_API_KEY" }
  }
}
```

| `kind` | Dipakai untuk | Bentuk request |
|---|---|---|
| `openai` | DeepSeek, Groq, OpenRouter, Mistral, Ollama, 9Router, gateway sendiri | `POST {endpoint}/chat/completions` |
| `anthropic` | Claude langsung ke Anthropic | `POST /v1/messages`, header `x-api-key` |
| `gemini` | Google AI Studio | `POST /v1beta/models/{model}:generateContent` |

Cara manggil satu model dari provider tertentu: tulis `nama@model`, misalnya
`gemini@gemini-2.5-flash`. Garis miring juga jalan (`gemini/gemini-2.5-flash`) selama
namanya terdaftar di `providers`. Awalan yang tidak dikenal dianggap bagian dari id model
dan tetap dikirim ke endpoint default, jadi id seperti `tokenharbor/deepseek-v4.1-flash:free`
tidak berubah perilakunya.

`keyEnv` membaca key dari environment variable, jadi key tidak perlu ditulis di file. Kalau
lebih suka langsung di file, ganti `keyEnv` menjadi `key`. File `providers.json` tetap
di-gitignore, tapi cara `keyEnv` lebih aman kalau foldernya ikut tersalin.

Urutan percobaan model: `CS_MODEL`, lalu `CS_MODEL_FALLBACK`, lalu `chain` dari
`providers.json`. Set `CS_PROVIDERS_FIRST=1` kalau mau chain didahulukan. Kalau satu model
gagal (429, 5xx, kuota habis, key salah), model berikutnya langsung dicoba dan alasannya
dikumpulkan di kolom error.

## Alur satu kali generate

1. Prompt dibentuk dari form dan mengikuti pola CS forum yang approved: kronologis lurus dari lahir,
   masa kecil, titik balik, sampai keadaan sekarang (`TRAINING_JGRP.md` merangkum contoh-contohnya).
   Paling banyak satu detail acak opsional ikut masuk dan hanya kalau cocok alami dengan alur. Dialog
   tidak lagi dipaksakan, karena CS approved kebanyakan tanpa dialog.
   Itu yang bikin teks lolos dari pola "narasi datar tanpa dialog" yang paling gampang kedeteksi.
2. Panggil model. Kalau 429/503/upstream mati/cloudflare 530, dicoba lagi sekali, lalu pindah ke
   model berikut di fallback chain.
3. Pass 1, rule engine lokal: buang watermark unicode, kutip keriting, em dash, emoji, markdown,
   label section, frasa klise Indonesia, dan sisa wrapper chatbot. Kalimat di atas 28 kata dipecah
   di koma sambung terdekat. Catat edit yang dikerjakan.
4. Pass 2 (opsional, default nyala): model mengedit draftnya sendiri sesuai daftar pola, termasuk
   menambah dialog kalau belum ada, lalu rule engine jalan lagi. Hasil pass 2 dipakai hanya kalau
   skornya tidak turun.
5. Hitung skor sebelum/sesudah, daftar tell yang tersisa, burstiness, TTR, dan kemiripan
   6-gram terhadap arsip. Kalau mirip arsip di atas 25%, UI kasih peringatan.

## Kalau cerita sudah terlanjur jadi dan tetap kedeteksi

Buka tab "Humanizer teks", tempel ceritanya, lalu tekan **Rewrite pakai model (perbaiki struktur)**.
Rule engine lokal tidak bisa mengarang dialog, jadi bagian itu harus lewat model. Yang dikerjakan:

- menambah minimal dua baris dialog pendek di adegan yang sudah ada
- memecah kalimat di atas 28 kata
- menyelipkan kalimat pendek 3-7 kata
- mengganti pembuka paragraf yang berupa penanda waktu
- mengubah paragraf inventaris jadi adegan

## API

| Method | Path | Isi |
|---|---|---|
| GET | `/` | UI |
| GET | `/api/health` | model, endpoint, jumlah arsip |
| GET | `/api/models` | daftar model dari endpoint |
| GET | `/api/library` | daftar cerita tersimpan |
| POST | `/api/generate` | form karakter, opsi `variants`, `pass2`, `model`, `max_tokens`, `temperature` |
| POST | `/api/rewrite` | satu teks, di-rewrite pakai model lalu rule engine |
| POST | `/api/humanize` | rule engine saja, tanpa API, tanpa kuota |
| POST | `/api/scan` | laporan tell saja, tidak mengubah teks |
| POST | `/api/similarity` | kemiripan 6-gram vs arsip |
| POST | `/api/save` `/api/delete` `/api/library/get` | kelola arsip |

Contoh:

```
curl -s localhost:8787/api/humanize -H "Content-Type: application/json" \
  -d '{"text":"Seiring berjalannya waktu, ia merupakan seorang anak yang penuh liku-liku."}'
```

## Arsip dan anti-plagiarisme

`data/library.jsonl` menyimpan tiap cerita yang kamu simpan. Dua gunanya:

- cek kemiripan 6-gram, jadi kamu tahu kalau CS baru mengulang kalimat CS lama
- bahan contoh sebelum ambil gaya narasi yang sudah dipakai (ganti preset kalau mirip)

Ambang batas praktis: di bawah 10% aman, 10-25% ganti beberapa kalimat, di atas 25% tulis ulang paragrafnya.

## Catatan jujur soal detektor

Skor di halaman ini mengukur kerapatan pola tell AI, bukan hasil ZeroGPT/GPTZero. Enam pola terakhir
(37-42) sengaja menghitung struktur, bukan kosakata: tanpa dialog, paragraf inventaris, kalimat
kepanjangan, pembuka penanda waktu, ritme seragam, variasi kata rendah. Sebelum pola itu ada,
cerita tanpa satu pun dialog bisa dapat skor 94 walau detektor langsung nangkap, jadi skornya bohong.

Detektor AI tetap tidak konsisten dan salah di dua arah: teks manusia bisa dicap AI, teks AI bisa
lolos. Yang benar-benar menurunkan risiko: dialogue, ritme bervariasi, detail yang cuma kamu yang
tahu, dan satu adegan yang terjadi di depan mata. Bagian yang masih terasa generik tetap harus
kamu tulis ulang sendiri.

## Kalau mau di-deploy ke VPS

Binary Windows ini tidak jalan di Linux. Di VPS: `cargo build --release` di sana (atau
`cargo build --release --target x86_64-unknown-linux-gnu` kalau ada cross-compiler), lalu
taruh di belakang nginx dan pindahkan key ke environment variable, jangan biarkan di `cs.env`
yang ke-commit. Versi lama repo `character-story` masih menyimpan token gateway di file publik
`api/generate-cs.js` — itu sudah kebaca siapa pun yang buka repo, sebaiknya token itu dirotasi.
