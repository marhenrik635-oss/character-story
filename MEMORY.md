# MEMORY.md — handoff untuk agent lain

Dokumen ini ditulis 2026-12-12 18:02 WIB (Asia/Jakarta, UTC+7) oleh agent Hermes
(Primrose) untuk dirinya sendiri, untuk sesi berikutnya, dan untuk agent mana pun di luar
Hermes yang membuka folder ini tanpa konteks chat sebelumnya.

Diperbarui 2026-12-12 18:31 WIB: endpoint pindah ke 9Router lokal (`127.0.0.1:20128`),
lihat bagian 3 dan 10.

Baca file ini dulu sebelum mengubah apa pun. Setelah itu `README.md` (dokumentasi untuk
manusia) dan `cs.env` (config aktif).

---

## 1. Ini project apa

`D:\character-story-rs` adalah generator Character Story (CS) untuk GTA SA-MP roleplay
server JGRP, ditulis ulang dari nol dalam Rust.

- Versi lama: `https://cs.vitalwounds.my.id` (repo `github.com/marhenrik635-oss/character-story`,
  Node + Vercel + satu serverless function). Salinannya ada di `D:\cs-rs-old`.
- Versi ini: satu binary Windows, server HTTP lokal, tanpa Node, tanpa build frontend,
  tanpa runtime eksternal. Ukuran exe 2.7 MB.
- Pemilik: Djatinegoro Notosaputro (Djati), siswa XI-F6 SMAN 1 Bae, Kudus. Pemakai JGRP.
  Bahasa komunikasi: Indonesia santai (lu-gw).

Kenapa ditulis ulang: versi Vercel butuh deploy tiap kali ubah prompt, dan logika
"humanizer"-nya cuma beberapa regex. Versi ini punya engine humanizer sendiri (42 pola),
cek kemiripan n-gram terhadap arsip cerita sendiri, dan bisa ganti model tanpa deploy.

---

## 2. Permintaan Djati, urut waktu (chatlog ringkas)

Sesi 2026-12-12, satu percakapan panjang. Yang dia minta, berurutan:

1. "Buat website character story JGRP, biar gak kedeteksi AI sama plagiarisme, pasangin skill
   `github.com/blader/humanizer`. Ingat-ingat kalau gue pernah bikin website CS. Bikin versi
   terbaru, versi Rust biar cepat. Workspace di disk D." Website lama: `cs.vitalwounds.my.id`,
   repo `marhenrik635-oss/character-story`.
2. Memberi endpoint baru (tunnel pribadi, alamatnya tidak ditulis di repo publik ini),
   token gateway (disimpan di `cs.env`, tidak di-commit), model `a`.
3. "Masih kedetect AI woi, sekarang aku bisa ganti model di webnya deh" + menempel satu CS
   Chamel Cooper yang ditandai detektor. Ini yang memicu iterasi struktur (pola 37-42).
4. Screenshot: semua model gagal, HTTP 530 Cloudflare Tunnel, dengan pertanyaan "kok gini ya?"
   Ini yang memicu `/api/diagnose` dan penggantian model default ke 3.6.
5. "Tinggalin MEMORY.md di folder itu, biar agent di luar Hermes tahu ini project apa,
   terakhir buat apa, apa yang bisa dilakukan." Dokumen yang sedang dibaca ini.

Cara dia menilai hasil: dia menempel output nyata dan menyebut apa yang salah ("masih
kedetect"), bukan memuji. Jangan mengklaim sesuatu beres tanpa angka dari tes.

---

## 3. Status terakhir (diperbarui 2026-12-13, multi-provider)

| Hal | Nilai |
|---|---|
| Server | jalan di `http://127.0.0.1:8787` (proses background, session Hermes `proc_fed10de48dbb`) |
| Versi | 1.0.0 |
| Model aktif | `gemini/gemini-3.6-flash` |
| Fallback | `tokenharbor/deepseek-v4.1-flash:free`, `gemini/gemini-4-hydrogen`, `oc/deepseek-v4.1-flash-free` |
| Endpoint | `http://127.0.0.1:20128/v1` (9Router lokal, bukan tunnel) |
| Arsip | 4 cerita di `data/library.jsonl` |
| Build | `cargo build --release` sukses, 17-29 detik di laptop Celeron N4020 |
| Test | `cargo test --release` 9 test, semua lolos |
| Provider tambahan | `src/providers.rs`: `openai` / `anthropic` / `gemini`, dikonfigurasi lewat `providers.json` (salin dari `providers.example.json`). Model dirujuk `nama@model`. Tanpa file itu, perilaku lama tetap sama |
| Cloudflare Worker | LIVE di https://character-story.vitalwounds.workers.dev (commit worker pertama, version e3298c5a). Kode `src/cf.rs` target wasm32, arsip di D1 `cs-library` binding `DB`, migrasi di `migrations/0001_init.sql`. Deploy: `npx wrangler deploy` (build command worker-build di `wrangler.toml`). Endpoint/key provider BELUM di-set sebagai secret, jadi generate remote masih balas "belum punya key" sampai `CS_ENDPOINT` + `CS_API_KEY` (atau `CS_PROVIDERS_JSON`) diisi ke URL publik. Tunnel lama sekarang HTTP 530. Tes lokal: salin `.dev.vars.example` jadi `.dev.vars`, `npx wrangler dev --local`, generate lolos lewat 9Router lokal |
| Secret di binary/repo | sudah dibersihkan. `DEFAULT_*` di `main.rs` kosong, `cs.env` dan `providers.json` di-gitignore. Token lama di `master` repo publik (versi Vercel) tetap perlu dirotasi |

Kalau server mati: `cd D:\character-story-rs && .\cs-rs.exe` (atau klik `start.bat`).
Kalau port 8787 dipakai proses lain yang sudah mati secara tidak bersih, cek
`netstat -ano | findstr 8787` lalu matikan PID-nya.

**Endpoint: pakai 9Router lokal, bukan tunnel (diperbarui 12 Des 2026 18:25).**
`cs.env` sekarang menunjuk `CS_ENDPOINT=http://127.0.0.1:20128/v1`, karena 9Router
jalan di mesin yang sama. Endpoint publik lama (tunnel cloudflare pribadi, alamatnya
tidak ditulis di repo publik ini) mati-hidup; saat flap,
SEMUA model ikut gagal dan generate balikin dinding HTML Cloudflare 530/524. Lokal
tidak flap. Kalau 9Router mati, error jadi "tidak bisa konek endpoint": nyalakan
9Router dulu (port ada di `%APPDATA%\9router\launcher.pid`).

Keadaan model per 17:45 tanggal itu (riwayat):

| model di gateway | hasil | penyebab |
|---|---|---|
| `a` (combo) | 429 | `FreeUsageLimitError`, kuota gratis OpenCode habis |
| `gemini/gemini-3.8-flash` | 503 | di dalamnya 429 `You exceeded your current quota` |
| `gemini/gemini-3.7-flash` | 503 | sama |
| `deepseek-web/*` | 502 | `DeepSeek rejected token: Authorization Failed` |
| `ag/*` (antigravity) | 403 | diblokir upstream |
| `gemini/gemini-3.6-flash` | 200 | hidup, satu-satunya |

Model yang dicek hidup di endpoint lokal (18:24): `gemini/gemini-3.6-flash`,
`gemini/gemini-4-hydrogen`, `tokenharbor/deepseek-v4.1-flash:free`,
`oc/deepseek-v4.1-flash-free`. Mati: 3.8 dan 3.7 (503 kuota), `deepseek-web/*` (503),
`mmf/mimo-auto` (502), `oc/jev-1.13-free` (400). Error 429/503 dari gateway tetap
bukan bug kode di folder ini, cukup pindah model.

Cara cepat tahu penyebab error: klik tombol **"Diagnosa semua model"** di tab Setelan,
atau `curl -s localhost:8787/api/diagnose`. Endpoint itu ngetes tiap model di fallback
chain dan menerjemahkan body error jadi verdict (`kuota habis`, `tunnel mati`,
`token upstream ditolak`, `diblokir cloudflare`, `ok`).

---

## 4. Cara menjalankan

```bash
cd /d/character-story-rs          # dari git-bash; di cmd pakai D:\character-story-rs
cargo build --release             # build; jangan dijalankan di foreground yang timeout-nya < 5 menit
cp target/release/cs-rs.exe ./cs-rs.exe
./cs-rs.exe                       # baca cs.env dari current directory
```

- Exe yang sedang jalan mengunci file, jadi `cargo build` berikutnya bisa gagal dengan
  `Access is denied (os error 5)` saat menyalin ke target. Matikan dulu prosesnya
  (`process_manage action=kill` kalau di Hermes, atau Task Manager), baru build.
- Jangan jalankan build pertama di foreground dengan timeout pendek. Pakai background
  plus notify (Hermes) atau `timeout 900`.
- Windows di mesin ini memakai toolchain `x86_64-pc-windows-gnu` (gcc), bukan MSVC.

Tes:

```bash
cargo test --release              # 9 test: unicode, header, dialog, ritme, split kalimat, dst
python3 tests/e2e.py              # tes end-to-end lewat HTTP, butuh server jalan + kuota model
python3 tests/probe_models.py     # probe model satu-satu (pakai urllib; bisa kena 403 cloudflare 1010)
```

Catatan: `probe_models.py` memakai urllib, dan Cloudflare di depan gateway memblokir UA
non-browser dengan 403 `error code: 1010`. Hasil "semua 403" dari script itu belum tentu
gateway mati, cek dulu dengan curl + User-Agent browser.

---

## 5. Peta file

| Path | Isi |
|---|---|
| `src/main.rs` (967 baris) | server `tiny_http`, route API, klien `ureq`, fallback model, arsip JSONL, kemiripan 6-gram, diagnosa |
| `src/humanize.rs` (1709 baris) | engine humanizer: tabel `META` (42 pola), tabel `SUBS` (penggantian frasa), pass kalimat, pemecah kalimat panjang, `analyze()` untuk skor |
| `src/prompt.rs` (270 baris) | system prompt anti-tell, 6 preset gaya narasi, seed detail acak, prompt pass-2 |
| `src/ui.rs` (800 baris) | seluruh HTML/CSS/JS, di-embed sebagai `const &str` raw string `r##"..."##` |
| `cs.env` | config aktif: endpoint, token, model, fallback, port, folder data |
| `cs-rs.exe` | binary hasil build (salinan dari `target/release/`) |
| `start.bat` | klik dua kali: buka browser lalu jalankan exe |
| `data/library.jsonl` | arsip cerita, satu JSON per baris |
| `tests/` | script tes + output tes terakhir (`gen*.json`, `his_*.txt`) |
| `Cargo.toml` | dependency: `tiny_http`, `serde_json`, `ureq` (native-tls). Tidak ada tokio, tidak ada regex |

Dependency sengaja sedikit: di Celeron 2 core, waktu compile itu biaya nyata. Menambah
`regex` atau `tokio` akan menambah 30-60 detik build dan tidak diperlukan, karena
matcher teks ditulis tangan di `humanize.rs` (`find_ci`, `replace_ci`, `split_sentences`).

---

## 6. Alur satu kali generate

Fungsi `handle_generate` di `src/main.rs`.

1. Form + 3 seed detail acak (`prompt::pick_seeds`, xorshift dari `seed`) disusun jadi
   system prompt + user prompt. Seed wajib masuk cerita sebagai kejadian, ini yang bikin
   dua cerita dengan data sama tetap berbeda isinya.
2. `chat()` dipanggil dengan rantai model `[utama, fallback...]`. Per model: 3 percobaan
   untuk 5xx dengan backoff 2s lalu 4s, 2 percobaan untuk error transport. 429 langsung
   pindah model (tidak ada gunanya retry). Header `User-Agent` browser selalu dikirim.
3. Hasil mentah lewat `humanize::humanize()`:
   - `norm_unicode`: buang zero-width/watermark, spasi homoglyph, kutip keriting, elipsis unicode
   - buang emoji, bold, bullet, heading markdown, label section (`Masa Kecil:`, `Bab 2:`)
   - `sentence_pass` **pertama**: buang wrapper chatbot, disclaimer, signposting, penutup
     mic-drop, kicker, pertanyaan retoris pendek. Kalimat yang memuat dialog tidak pernah dibuang.
   - `SUBS`: penggantian frasa klise (EN + ID), copula avoidance, em dash, kutip keriting
   - `sentence_pass` **kedua**: karena penghapusan frasa bisa membentuk pola baru
     (`Tentu, berikut adalah cerita tentang X` jadi `Tentu, X`), urutan ini penting.
   - `split_long_sentences`: pecah kalimat > 28 kata tepat sebelum kata sambung setelah koma
   - `tidy`: spasi, tanda baca ganda, kapitalisasi awal kalimat, buang kata sambung menggantung
4. Kalau `pass2` nyala (default), `chat()` dipanggil lagi dengan `prompt::rewrite_system`
   yang menyuruh model memperbaiki struktur (tambah dialog kalau belum ada, pecah kalimat,
   selipkan kalimat pendek, ganti pembuka penanda waktu). Hasil pass 2 dipakai hanya kalau
   skornya tidak turun.
5. `analyze()` menghitung skor sebelum/sesudah, daftar tell, burstiness, TTR, dan
   `max_similarity` membandingkan hasil dengan arsip.

Latency terukur: 35-48 detik dengan pass2 mati, 90-220 detik dengan pass2 nyala, di gateway
yang sedang sehat. Ini bukan bug performa, itu waktu model.

---

## 7. Engine humanizer: 42 pola

Sumber pola 1-34: skill `humanizer` (port dari `github.com/blader/humanizer`, MIT, yang
berbasis Wikipedia "Signs of AI writing"). Pola 35-42 tambahan khusus CS JGRP.

Dua kelompok, dan pembagian ini yang menjaga output tetap bisa dibaca:

**Diedit otomatis** (aman, lokal, tingkat kata/kalimat):
2 penutup mic-drop, 8 em dash, 10 hyphen, 12 kosakata AI, 13 signifikansi, 16 bahasa jualan,
18 copula avoidance (`merupakan` jadi `adalah`), 19 bold, 20 heading/emoji, 21 kutip keriting,
22 sisa chatbot, 23 disclaimer, 24 heading diulang, 25 nulis tentang dokumen, 26 penjelasan
ulang, 27 trope otoritas, 28 signposting, 32 pertanyaan retoris, 33 tic pembuka, 34 kicker,
35 klise CS JGRP, 39 kalimat kepanjangan.

**Hanya dilaporkan** (butuh keputusan penulis, kalau diedit otomatis hasilnya lebih rusak):
1 kontras not-X-but-Y, 5 berdebat tanpa lawan, 6 triad dipaksa, 7 pembuka berulang,
11 pasif, 14 koneksi kabur, 15 frasa -ing dangkal, 17 otoritas pinjaman, 29 heading diulang,
30 metafora paksa, 31 fragmentasi dramatis, 36 pertanyaan retoris, 37 tanpa dialog,
38 paragraf inventaris, 40 pembuka penanda waktu, 41 ritme seragam, 42 variasi kata rendah.

Skor: `100 - Σ (bobot × min(jumlah, 4))`, dibulatkan, dijepit 0-100. Bobot ada di `META`
dalam `humanize.rs`. Bobot terberat: 37 tanpa dialog (10), 1 dan 38 (9 dan 8), 41 (8),
3 dan 22 (8-9). Artinya skor tinggi tidak berarti teks aman, lihat bagian 12.

Tambahan penting:

- Tabel `SUBS` urut dari frasa panjang ke pendek. Menambah entri harus menjaga urutan itu.
- `replace_ci` sadar batas kata (`is_word_byte` menganggap byte >= 0x80 sebagai huruf), jadi
  `merupakan` tidak memotong kata lain dan UTF-8 tidak rusak.
- Jangan pernah menyunting di dalam tanda kutip. Dialog adalah bagian paling manusiawi dari
  cerita, dan setiap penggantian frasa di dalamnya merusaknya.
- Jangan tambahkan pembersihan spasi di sekitar tanda kutip. `, "..."` yang jadi `,"..."`
  merusak seluruh dialog dalam sekali jalan (pernah terjadi, sudah dihapus).

---

## 8. API

| Method | Path | Fungsi |
|---|---|---|
| GET | `/` | UI satu halaman |
| GET | `/api/health` | versi, model, fallback, endpoint, jumlah arsip |
| GET | `/api/models` | daftar id model dari gateway (dipakai dropdown) |
| GET | `/api/diagnose` | tes tiap model di fallback chain, verdict + saran per model |
| GET | `/api/library` | daftar cerita tersimpan (tanpa isi teks) |
| POST | `/api/generate` | body form karakter; field opsional `variants`, `pass2`, `model`, `max_tokens`, `temperature`, `seed` |
| POST | `/api/rewrite` | satu teks, diperbaiki model lalu lewat rule engine. Ini jalur untuk cerita yang sudah jadi |
| POST | `/api/humanize` | rule engine saja, tanpa API, tanpa kuota |
| POST | `/api/scan` | laporan tell saja, teks tidak diubah |
| POST | `/api/similarity` | kemiripan 6-gram vs arsip, plus `refs[]` pembanding bebas |
| POST | `/api/save` | simpan cerita ke arsip (`title`, `text`, `score`, `model`) |
| POST | `/api/library/get` | ambil satu cerita (`id`) |
| POST | `/api/delete` | hapus satu cerita (`id`) |

Contoh tanpa kuota API:

```bash
curl -s localhost:8787/api/humanize -H "Content-Type: application/json" \
  -d '{"text":"Seiring berjalannya waktu, ia merupakan anak penuh liku-liku."}'
```

Response `humanize` memuat `story` (hasil), `before` dan `after` (laporan skor + tell),
dan `edits` (daftar frasa yang diedit beserta jumlahnya).

Kemiripan: shingle 6 kata, containment `|A∩B| / |A|` dalam persen. Di atas 25 persen
UI memberi peringatan, karena itu tanda cerita baru mengulang kalimat cerita lama.

---

## 9. Config (`cs.env`)

```
CS_ENDPOINT=http://127.0.0.1:20128/v1            # 9Router lokal, tanpa /chat/completions
CS_API_KEY=...                                    # token gateway, jangan di-commit
CS_MODEL=gemini/gemini-3.6-flash
CS_MODEL_FALLBACK=tokenharbor/deepseek-v4.1-flash:free,gemini/gemini-4-hydrogen,oc/deepseek-v4.1-flash-free
CS_BIND=127.0.0.1
CS_PORT=8787
CS_DATA=./data
```

Prioritas: environment variable > `cs.env` > default di binary. Default di binary sekarang
kosong semua (endpoint, key, model, fallback), jadi repo publik ini aman dibuka. Tanpa
`cs.env`, UI dan `/api/humanize` tetap jalan, tapi generate gagal dengan pesan belum ada key.

Ganti model tanpa restart: pilih dari dropdown di form Generator (dikirim sebagai override
per request). Ganti default permanen: ubah `CS_MODEL` lalu restart exe.

---

## 10. Riwayat kerja (timeline 2026-12-12)

| Jam | Kejadian |
|---|---|
| 16:03 | folder dibuat, `cargo fetch`, dependency dipilih |
| 16:13 | `humanize.rs`, `prompt.rs` ditulis |
| 16:18 | build pertama sukses (19 detik), binary 2.6 MB |
| 16:21 | test pertama: 5 test, satu gagal (label section tidak terdeteksi), diperbaiki |
| 16:27 | generate pertama lewat gateway: 398 kata, 4 paragraf, skor 94, 90 detik |
| 16:30 | perbaikan `tidy` (dialog rusak karena pembersihan spasi kutip) |
| 16:40 | UI diuji di browser, 5 tab berfungsi, health + library + humanize jalan |
| 16:59 | iterasi 2: 6 pola struktural baru (37-42), prompt wajib dialog, pemecah kalimat panjang |
| 17:10 | cerita Chamel Cooper milik Djati discan: skor 94 jadi 67 (jujur), lalu rewrite model jadi 88 |
| 17:30 | retry 5xx + dropdown model di form |
| 17:45 | semua model gagal: diagnosa menemukan 4 penyebab berbeda per route, 3.6 satu-satunya yang hidup |
| 17:52 | `/api/diagnose` + tombol Diagnosa, UA browser, retry 3x, `CS_MODEL` pindah ke 3.6 |
| 18:00 | generate terverifikasi: 48 detik, skor 82 jadi 88, dialog 2 baris |
| 18:24 | keluhan ulang: style `orang-pertama` error, "semua model gagal" 530. Akar: tunnel flap, bukan POV |
| 18:25 | `CS_ENDPOINT` pindah ke 9Router lokal `127.0.0.1:20128/v1`, chain model diganti yang hidup, pesan error `chat()` pakai `verdict()` bukan HTML mentah |
| 18:31 | rebuild + restart; generate gaya `orang-pertama` sukses: 397 kata, skor 88, 0 error |

Detail lengkap ada di `C:\Users\Djatinegoro\Documents\prim-vault\Log-2026-12-12.md`
(bagian "Proyek: cs-rs" dan "Iterasi 2/3").

---

## 11. Hasil tes nyata (bukan perkiraan)

| Skenario | Hasil |
|---|---|
| Generate Marcus Delgado, pass2 nyala | 398 kata, 4 paragraf, skor 94, kemiripan arsip 0%, 90 detik |
| Generate Marcus varian 2, gaya testimoni | 427 kata, kemiripan dengan varian 1 = 0%, 219 detik |
| Generate Rico Alvarez, pass2 mati | 358 kata, dialog 2 baris, skor 86, 35 detik |
| Generate Marcus ulang setelah ganti model | 428 kata, dialog 2 baris, burstiness 8.5, skor 88, 48 detik |
| Humanize teks slop parah (banyak klise) | skor 15 jadi 85, tell 20 jadi 2 |
| Cerita Chamel milik Djati, scan | skor 94 (engine lama, bohong) jadi 67 (engine sekarang) |
| Cerita Chamel, rewrite pakai model | skor 88, dialog 2 baris masuk, sisa 2 tell struktural |
| Baseline: teks tanpa dialog & ritme rata | test `flags_missing_dialogue_and_flat_rhythm` memastikan skor < 85 |

File hasil: `tests/gen1.json`, `tests/gen2.json`, `tests/gen3.json`,
`tests/his_model_fixed.txt` (versi Chamel yang sudah diperbaiki model),
`tests/his_rule_fixed.txt` (versi rule engine saja).

---

## 12. Batasan yang harus disampaikan jujur ke Djati

- Skor di aplikasi ini mengukur **kerapatan pola tell AI**, bukan hasil ZeroGPT/GPTZero.
  Detektor AI tidak konsisten dan salah di dua arah. Jangan pernah menjanjikan "pasti lolos".
- Pola 1-34 menangkap kosakata dan format. Yang benar-benar dibaca detektor adalah
  perplexity dan burstiness, dan itu hanya berubah kalau struktur ceritanya berubah
  (dialog, adegan, ritme). Itu sebabnya pola 37-42 ditambahkan: sebelumnya cerita tanpa
  satu pun dialog bisa dapat skor 94 padahal langsung ditandai AI.
- Rule engine lokal tidak bisa mengarang dialog, karena itu perubahan fakta. Jalur untuk
  cerita yang sudah jadi adalah tombol "Rewrite pakai model (perbaiki struktur)".
- Sisa tell struktural (triad, pembuka berulang) sengaja dibiarkan sebagai laporan. Itu
  bagian yang harus ditulis ulang Djati sendiri.
- Detektor juga menandai CS genre ini karena temanya (narkoba, kriminal). Itu bukan soal
  gaya bahasa, dan tidak bisa diperbaiki prompt.

---

## 13. Kalau mau melanjutkan (urutan yang disarankan)

1. **Cek gateway dulu** sebelum menyentuh kode: `curl -s localhost:8787/api/diagnose`.
   Kalau semua model gagal karena kuota atau tunnel, tidak ada yang bisa diperbaiki di sini.
2. Kalau mau kualitas teks lebih tinggi: naikkan `paragraphs` dan `words`, hidupkan `pass2`,
   dan ganti `style` (6 preset, `src/prompt.rs`). Gaya `fragmen` dan `catatan-harian`
   menghasilkan struktur paling tidak seragam.
3. Kalau mau menambah pola baru: tambah entri di `META` (`humanize.rs`), lalu deteksi di
   `analyze()`. Taruh setelah blok pattern 40 dan sebelum perhitungan statistik, karena
   `counts` harus lengkap sebelum loop skor.
4. Kalau mau pola itu ikut diedit otomatis: tambahkan ke `SUBS` (urutan panjang ke pendek),
   atau tulis fungsi pass baru dan panggil sebelum `tidy`. Selalu tambah unit test.
5. Kalau mau dipakai online: build di VPS Linux (`cargo build --release` di sana), taruh
   `CS_API_KEY` di environment variable, pasang di belakang nginx. Jangan pakai quick tunnel.

Aturan kerja yang sudah terbukti di project ini:

- Setelah ubah apa pun: `cargo test --release`, lalu restart exe (file exe terkunci saat jalan).
- Jangan menambah dependency tanpa alasan kuat, waktu build di mesin ini nyata.
- Setiap perilaku baru di engine harus punya unit test di modul `tests` `humanize.rs`.
- Kalau mengecek hasil, pakai angka (`cargo test`, `/api/diagnose`, `tests/*.json`), jangan
  menebak dari potongan output terminal.