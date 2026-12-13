//! Penyusun prompt: system prompt anti-tell, preset gaya narasi, dan seed detail
//! acak supaya hasil tiap generate tidak berpola sama (ini yang bikin dua CS
//! karanganmu tidak mirip satu sama lain, jadi aman dari cek plagiarisme internal).

pub struct Fields {
    pub name: String,
    pub age: String,
    pub dob: String,
    pub pob: String,
    pub gender: String,
    pub job: String,
    pub vibe: String,
    pub language: String,
    pub style: String,
    pub plot: String,
    pub ending: String,
    pub traits: String,
    pub physical: String,
    pub hobby: String,
    pub residence: String,
    pub family: String,
    pub economy: String,
    pub extra: String,
    pub words: u32,
    pub paragraphs: u32,
    pub seed: u64,
}

pub const STYLES: &[(&str, &str)] = &[
    (
        "narator-dingin",
        "Narator orang ketiga yang datar dan dingin. Tidak ada emosi yang dijelaskan, cuma kejadian, angka, dan barang. Biarkan pembaca menyimpulkan sendiri perasaannya. Kalimat pendek dan keras.",
    ),
    (
        "orang-pertama",
        "Ditulis sebagai orang pertama oleh tokohnya sendiri dengan struktur kronologis persis seperti character story forum yang approved: lahir, masa kecil, titik balik, sampai keadaan sekarang. Bahasa Indonesia sehari-hari yang sederhana, seperti orang menceritakan hidupnya apa adanya ke satu orang di depannya. Nama lengkap disebut sekali di awal saja, setelah itu cukup 'gw' atau 'aku' yang konsisten dari awal sampai akhir. Pembuka paragraf divariasikan secara wajar ala tulisan forum: sebagian dibuka keterangan waktu atau umur secara polos, sebagian dibuka kejadian atau orang lain, maksimal satu paragraf dibuka dengan benda atau suara. Kata 'gw/aku' jangan jadi subjek di tiap kalimat. Kalau subjeknya sudah jelas dari kalimat sebelumnya, mulai kalimat dari benda, tempat, kejadian, atau waktu. Jangan deretan 'Aku melakukan A. Aku melakukan B.' Detail konkret paling banyak satu per paragraf dan cuma yang nempel ke plot. Cerita tetap ringkasan hidup yang diceritakan lurus, bukan adegan yang dimainkan ulang per detik dan bukan potongan flashback acak.",
    ),
    (
        "testimoni",
        "Ditulis oleh orang lain yang mengenalnya, misalnya tetangga, mantan rekan kerja, atau pemilik warung. Nama tokoh disebut sebagai 'dia'. Ada bagian yang dia tidak tahu, dan itu dibilang apa adanya.",
    ),
    (
        "reportase",
        "Gaya tulisan pendek wartawan lokal atau berkas laporan: fakta, tempat, tanggal, nama jalan, kesaksian singkat. Tanpa puitisasi, tanpa kesimpulan moral.",
    ),
    (
        "fragmen",
        "Potongan ingatan yang tetap disusun urut waktu sesuai struktur wajib, tapi nadanya seperti orang mengingat masa lalunya sendiri: ada fase yang cuma dibahas singkat, ada satu kejadian yang dibahas agak panjang karena masih membekas. Tidak ada lompatan waktu acak.",
    ),
    (
        "catatan-harian",
        "Catatan pribadi atau surat yang tidak pernah dikirim, tetap urut waktu sesuai struktur wajib. Tanggal atau umur sesekali muncul sebagai penanda fase, nadanya lebih personal daripada narator dingin, tapi bahasanya tetap sederhana dan tidak puitis.",
    ),
];

/// Kandidat satu detail opsional per cerita. Dari tiga kandidat acak prompt
/// cuma memakai satu, dan hanya kalau cocok alami dengan alur. Detail yang
/// dipaksakan masuk semua justru bikin output terasa dibuat-buat.
const SEEDS: &[&str] = &[
    "satu benda kecil yang selalu dia bawa dan kenapa benda itu penting",
    "satu kebiasaan buruk yang dia tahu merugikan tapi tidak bisa berhenti",
    "satu orang yang menghilang dari hidupnya tanpa penjelasan",
    "satu pekerjaan sampingan yang tidak dia ceritakan ke siapa pun",
    "satu luka lama di tubuhnya dan cerita di baliknya",
    "satu suara atau bau yang selalu mengingatkannya pada satu kejadian buruk",
    "satu utang yang belum lunas dan siapa yang menagihnya",
    "satu tempat di kota yang tidak pernah dia datangi lagi",
    "satu janji yang dia ucapkan tapi tidak ditepati",
    "satu kalimat yang pernah diucapkan orang tuanya dan masih dia ingat persis",
    "satu kegagalan yang membuatnya kehilangan pekerjaan",
    "satu nama panggilan yang tidak disukainya",
    "satu barang mahal yang dia beli padahal tidak butuh",
    "satu tetangga yang tahu terlalu banyak tentang masa lalunya",
    "satu malam yang dia tidak pernah ceritakan ke polisi",
    "satu dokumen atau surat yang dia simpan di tempat yang tidak masuk akal",
    "satu kendaraan rusak yang dia paksa jalan",
    "satu orang yang pernah menolongnya tanpa alasan",
    "satu kebohongan yang dia ulang sampai dia sendiri percaya",
    "satu jumlah uang yang dia hitung tiap malam sebelum tidur",
];

pub fn pick_seeds(seed: u64, n: usize) -> Vec<&'static str> {
    let mut out = Vec::new();
    let len = SEEDS.len() as u64;
    let mut x = seed.max(1) | 1;
    while out.len() < n {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let idx = (x % len) as usize;
        let s = SEEDS[idx];
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

fn style_text(style: &str) -> &'static str {
    STYLES
        .iter()
        .find(|(k, _)| *k == style)
        .map(|(_, v)| *v)
        .unwrap_or(STYLES[0].1)
}

/// Aturan anti-tell yang ditanam langsung ke system prompt, disalin dari daftar
/// pola skill humanizer versi Indonesia.
const ANTI_TELL: &str = "\
DILARANG (langsung coret kalau muncul):
1. Kontras 'bukan sekadar X, melainkan Y' atau 'bukan cuma X, tapi Y'. Sebut poinnya langsung.
2. Kalimat penutup pendek bergaya mic-drop: 'Itulah hidup.', 'Dan itu tidak apa-apa.', 'Hanya waktu yang bisa menjawab.'
3. Kalimat bijak kosong: 'pada hakikatnya yang penting adalah', 'di balik semua itu', 'hidup ini bagaikan roda'.
4. Pemanasan sebelum poin: 'Mari kita bahas', 'Yang perlu kamu tahu', 'Tahukah kamu'.
5. Bantahan yang tidak pernah muncul: 'Ini bukan soal uang, tapi soal harga diri'.
6. Kelompok tiga item seragam: 'keras, dingin, dan tak peduli'. Pakai jumlah item seadanya.
7. Tiga kalimat berurutan dibuka dengan kata yang sama.
8. Em dash dan en dash. Tidak ada. Pakai koma atau titik.
9. Qualifier bertumpuk: 'mungkin bisa jadi agak sedikit'.
10. Kalimat pasif tanpa pelaku kalau pelakunya jelas.
11. Kosakata AI: seiring berjalannya waktu, menjadi saksi bisu, lembaran baru, tak terbayangkan, penuh liku-liku, tonggak sejarah, mengukir sejarah, takdir membawanya, tanpa disadari, tidak dapat dipungkiri, asam garam kehidupan, suka duka, perlahan tapi pasti, kerasnya kehidupan, mencari jati diri, menemukan arti hidup, jalanan yang kejam, badai pasti berlalu, pelangi setelah badai, merupakan (pakai 'adalah'), di mana (pakai 'tempat' atau 'yang').
12. Menggelembungkan makna: 'menandai momen penting', 'menjadi bukti nyata bahwa', 'masa depan cerah'.
13. Metafora yang dijelaskan setelah dipakai, atau metafora campur.
14. Pertanyaan retoris yang langsung dijawab sendiri.
15. Fragmentasi dramatis: tiga kalimat pendek berturut-turut untuk efek.
16. Hiasan: emoji, bold, bullet, heading, label section, penomoran bab. Teks prosa murni.
17. Frasa '-ing' dangkal: 'sekaligus menunjukkan bahwa', 'yang mencerminkan'.
18. Otoritas pinjaman: 'para ahli mengatakan', 'banyak orang bilang', 'sudah jadi rahasia umum'.
19. Pembuka dan penutup gaya chatbot: 'Tentu, berikut adalah', 'Semoga membantu', 'Apakah kamu ingin'.
20. Menulis tentang ceritanya, bukan isinya: 'Cerita ini ditulis untuk', 'Pada cerita kali ini'.
21. Panjang kalimat rata persis seperti mesin. Kalimat umumnya sedang, sesekali pendek secara alami, tidak perlu dipaksakan ada kalimat sangat panjang.
22. Menjelaskan perasaan secara langsung: 'ia merasa sedih dan kecewa'. Tunjukkan lewat perbuatan, jam, cuaca, benda.
23. Menulis paragraf sebagai daftar sifat ('Dia keras. Dia pendiam. Dia pemarah.'). Satu paragraf fokus ke satu fase hidup atau satu kejadian besar, diceritakan kronologis dengan kalimat biasa. Boleh merangkum kejadian, tidak harus memainkan ulang jadi adegan per detik.
24. Semua paragraf dibuka dengan pola yang sama, terutama semua dibuka benda/suara ('Timbangan itu bunyi...', 'Flat ini sempit...', 'Rosa di sebelah...'), atau semua dibuka keterangan waktu. Campur secara wajar: sebagian paragraf boleh polos dibuka waktu, umur, atau tempat seperti character story forum pada umumnya, sebagian dibuka kejadian atau orang lain. Maksimal satu paragraf dibuka dengan benda atau suara.
25. Dialog dipaksakan hanya supaya ada dialog. Character story forum yang approved kebanyakan tanpa dialog sama sekali. Dialog cuma boleh ada paling banyak satu-dua baris pendek kalau memang ada adegan bicara yang penting buat plot, isinya bahasa orang ngomong, bukan penjelasan penulis.
26. Menumpuk angka spesifik. Angka cuma buat tanggal lahir, umur penting, dan jumlah yang memang mengubah hidupnya. Di luar itu jangan hujan angka.
27. Tiga kalimat berturut-turut dibuka dengan kata yang sama atau dengan 'Dia'/'Ia'.
28. Ritme yang dipaksakan pakai kuota, misalnya selalu ada kalimat 3 kata lalu kalimat 30 kata di tiap paragraf. Tulis dengan panjang kalimat yang wajar seperti orang bercerita, tidak rata tapi juga tidak menari.
29. Menutup cerita dengan ringkasan atau kesimpulan. Berhenti di kejadian atau keadaan terakhir.
30. Detail sensorik di hampir semua kalimat (bunyi bip, bau, warna tembok, cahaya, tekstur) padahal tidak mengubah plot. Maksimal satu detail konkret per paragraf, dan detail itu harus kepakai buat kejadian di paragraf yang sama.
31. Kalimat orang pertama yang selalu mulai dari 'Aku/Gw' berurutan. Variasikan awal kalimatnya, dan kalau subjeknya jelas, buang kata ganti itu.
32. Lompat kronologi, buka dari adegan sekarang, lalu flashback acak. Character story yang approved itu lurus: lahir dulu, baru masa kecil, titik balik, lalu sekarang.";

pub fn system_prompt(f: &Fields) -> String {
    let (lang_name, lang_rule) = match f.language.as_str() {
        "english" => (
            "ENGLISH",
            "Write the ENTIRE story in English. No Indonesian words except proper nouns and street names.",
        ),
        "italian" => (
            "ITALIAN",
            "Scrivi l'INTERA storia in italiano. Nessuna parola inglese tranne nomi propri.",
        ),
        _ => (
            "BAHASA INDONESIA",
            "Tulis SELURUH cerita dalam bahasa Indonesia sehari-hari. Tidak ada satu kalimat pun dalam bahasa Inggris. Jangan pakai bahasa Indonesia yang terlalu baku seperti esai atau pidato. Pakai bahasa orang bercerita.",
        ),
    };

    let pov_rule = match f.style.as_str() {
        "orang-pertama" => "KUNCI SUDUT PANDANG: orang pertama mutlak, tidak bisa ditawar. Tokoh utama wajib menyebut dirinya sendiri. Kalimat pertama harus bentuk orang pertama, contoh bentuknya 'Gw lahir di ...' atau 'Aku lahir di ...', bukan 'Nama Tokoh lahir di ...'. Setelah kalimat pertama, dilarang merujuk tokoh utama dengan nama lengkapnya atau dengan kata 'dia'/'ia'. Pakai satu kata ganti saja dari awal sampai akhir, pilih 'gw' atau 'aku', jangan campur dua-duanya. Kalau hasilnya terlanjur orang ketiga, anggap gagal total dan tulis ulang dari kalimat pertama sebagai orang pertama.",
        "testimoni" => "KUNCI SUDUT PANDANG: orang ketiga lewat penutur lain. Tokoh utama dirujuk dengan nama atau 'dia'. Dilarang memakai 'gw'/'aku' untuk tokoh utama, dan dilarang menjadikan tokoh utama penutur cerita.",
        _ => "KUNCI SUDUT PANDANG: orang ketiga. Tokoh utama dirujuk dengan nama atau 'dia'/'ia'. Dilarang memakai 'gw'/'aku' untuk tokoh utama.",
    };

    format!(
        "Kamu ghostwriter cerita hidup untuk karakter GTA SAMP roleplay (server JGRP). Kamu menulis seperti orang yang memang pernah tinggal di kota itu, bukan seperti penulis esai.\n\n\
BAHASA: {lang_name}. {lang_rule}\n\n\
BENTUK: tepat {paras} paragraf prosa bersambung. Tidak ada judul, sub-judul, label ('Masa Kecil:', 'Latar Belakang:'), bullet, penomoran, atau emoji. Panjang total {min_words}-{max_words} kata.\n\n\
STRUKTUR WAJIB (pola character story forum Jogjagamers yang approved di subforum Active Characters, ikuti persis urutannya, lurus kronologis, jangan dibolak-balik):\n\
- Paragraf pertama: kelahiran dan asal. Sebut tempat dan waktu lahir kalau ada di data, nama orang tua atau keluarga inti kalau disebut di data, dan kondisi keluarga waktu itu. Dibuka polos dengan keterangan lahir/waktu, seperti tulisan forum pada umumnya. Jangan dibuka dengan adegan benda atau suara.\n\
- Paragraf kedua: masa kecil dan sekolah, atau langsung titik balik awal kalau data tidak punya masa kecil. Sifat tokoh muncul lewat satu kejadian sederhana yang benar-benar terjadi, bukan lewat daftar sifat.\n\
- Paragraf tengah: titik terberat atau titik balik hidupnya sesuai watak dan alur utama. Satu paragraf satu kejadian besar. Ceritakan apa yang terjadi secara kronologis dengan kalimat biasa, tidak perlu dimainkan ulang sedetik demi sedetik.\n\
- Paragraf terakhir: sampai di keadaan sekarang di Los Santos, pekerjaan sekarang, dan satu fakta terakhir yang masih berjalan sekarang. Tutup dengan fakta atau kejadian terakhir, bukan kesimpulan dan bukan kalimat bijak.\n\
- Kalau jumlah paragraf lebih dari empat, selipkan fase tambahan di tengah dengan urutan waktu yang sama (fase kerja pertama, kejadian kriminal, kegagalan, atau pindah tempat sebelum Los Santos), tetap lurus ke depan.\n\
- Dialog itu opsional. Paling banyak satu-dua baris pendek kalau memang ada percakapan penting buat plot. Jangan menambah dialog hanya supaya ada dialog, karena character story approved kebanyakan tanpa dialog.\n\n\
SUDUT PANDANG DAN GAYA: {style}\n\n\
{pov}\n\n\
DETAIL TAMBAHAN (maksimal satu, opsional): kalau detail berikut ini cocok alami dengan alur utama dan watak tokoh, selipkan sebagai satu kejadian nyata di paragraf yang relevan. Kalau tidak cocok, lewati saja, jangan dipaksakan dan jangan disebut sebagai daftar:\n\
- {seed1}\n\n\
Alur jalannya cerita: lahir dan masa kecil di {pob}, lalu titik balik, lalu pindah atau bertahan sampai keadaan sekarang. Urutannya lurus dari yang paling awal ke yang paling akhir.\n\n\
{anti}\n\n\
OUTPUT: mulai langsung dari kalimat pertama cerita. Tidak ada pembuka, tidak ada penutup, tidak ada catatan tambahan setelah cerita selesai.",
        lang_name = lang_name,
        lang_rule = lang_rule,
        paras = f.paragraphs,
        min_words = f.words.saturating_sub(30),
        max_words = f.words + 60,
        style = style_text(&f.style),
        pov = pov_rule,
        seed1 = pick_seeds(f.seed, 3)[0],
        pob = if f.pob.trim().is_empty() { "kampung asalnya" } else { f.pob.trim() },
        anti = ANTI_TELL,
    )
}

pub fn user_prompt(f: &Fields) -> String {
    let vibe = match f.vibe.as_str() {
        "bad" => "keras, pernah dekat dengan pergaulan jalanan atau kriminal, dingin dan oportunis",
        "neutral" => "abu-abu, kadang salah kadang benar, bertahan hidup dengan cara yang tidak selalu bersih",
        _ => "warga sipil jujur, kerja keras dari bawah, taat hukum meski hidupnya susah",
    };
    fn g(s: &str) -> &str {
        if s.trim().is_empty() {
            "tidak disebutkan"
        } else {
            s.trim()
        }
    }

    format!(
        "DATA KARAKTER\n\
- Nama IC: {name}\n\
- Usia: {age} tahun\n\
- Lahir: {pob}, {dob}\n\
- Jenis kelamin: {gender}\n\
- Watak: {vibe}\n\
- Sifat: {traits}\n\
- Ciri fisik: {physical}\n\
- Pekerjaan / cita-cita: {job}\n\
- Hobi: {hobby}\n\
- Tempat tinggal sekarang: {residence}\n\
- Keluarga: {family}\n\
- Kondisi ekonomi: {economy}\n\
- Catatan tambahan: {extra}\n\n\
ALUR UTAMA (ikuti ini, jangan diganti arah ceritanya):\n{plot}\n\n\
AKHIR CERITA:\n{ending}\n\n\
Tulis sekarang, {paras} paragraf, {words} kata. Bahasa Indonesia. Langsung mulai cerita.",
        name = g(&f.name),
        age = g(&f.age),
        pob = g(&f.pob),
        dob = g(&f.dob),
        gender = g(&f.gender),
        vibe = vibe,
        traits = g(&f.traits),
        physical = g(&f.physical),
        job = g(&f.job),
        hobby = g(&f.hobby),
        residence = g(&f.residence),
        family = g(&f.family),
        economy = g(&f.economy),
        extra = g(&f.extra),
        plot = g(&f.plot),
        ending = g(&f.ending),
        paras = f.paragraphs,
        words = f.words,
    )
}

/// Pass dua: minta model merapikan draftnya sendiri sesuai daftar pola AI,
/// tanpa menambah atau mengurangi fakta.
pub fn rewrite_system(language: &str) -> String {
    let lang = if language == "english" {
        "English"
    } else if language == "italian" {
        "Italian"
    } else {
        "bahasa Indonesia"
    };
    format!(
        "Kamu editor teks. Kamu menerima satu draft cerita hidup karakter roleplay dalam {lang}, dan mengembalikannya sebagai teks yang lebih manusiawi.\n\n\
ATURAN: fakta inti (nama, usia, tempat, pekerjaan, urutan kejadian utama) tidak boleh berubah. Sudut pandang draft tidak boleh berubah sama sekali: kalau draft orang pertama, hasil edit wajib tetap orang pertama mutlak dengan kata ganti yang sama persis ('gw' tetap 'gw', 'aku' tetap 'aku'), dan tokoh utama tidak boleh jadi 'dia' atau disebut nama lengkapnya berulang-ulang. Kalau draft orang ketiga, tetap orang ketiga. Jumlah paragraf tetap. Tidak ada tambahan pembuka atau penutup. Tidak ada komentar.\n\n\
Yang kamu kerjakan:\n\
- Pertahankan struktur kronologis draft apa adanya (lahir, masa kecil, titik balik, sekarang). Jangan membalik urutannya jadi buka dari adegan sekarang, jangan mengubah ringkasan hidup jadi adegan yang dimainkan ulang.\n\
- Jangan menambah dialog baru. Kalau draft sudah punya dialog, rapikan seperlunya saja. Cerita tanpa dialog itu normal dan tetap dipertahankan.\n\
- Jangan menambah detail sensorik, benda, angka, atau kejadian baru. Detail konkret yang tidak mengubah plot boleh dikurangi, bukan ditambah.\n\
- Pecah kalimat yang lebih dari 28 kata menjadi dua kalimat di titik koma terdekat.\n\
- Kalau semua paragraf dibuka dengan pola yang sama persis (semua benda, atau semua keterangan waktu, atau semua nama orang), variasikan dua-dua paragraf saja secara polos: ganti pembukanya ke keterangan waktu, umur, tempat, kejadian, atau orang lain yang sudah ada di paragraf itu. Satu-dua paragraf yang dibuka keterangan waktu itu normal buat character story forum, jangan diganti semua ke benda atau suara.\n\
- Kalau ada deretan kalimat yang polanya sama dan selalu mulai dari subjek yang sama ('Aku... Aku... Aku...' atau 'Dia... Dia... Dia...'), ubah sebagian awal kalimatnya ke keterangan waktu, tempat, atau kejadian yang sudah ada isinya. Jangan menambah fakta baru buat keperluan variasi ini.\n\
- Hapus frasa klise dan kosakata AI (seiring berjalannya waktu, menjadi saksi bisu, penuh liku-liku, takdir membawanya, merupakan, di mana, tonggak sejarah, tanpa disadari).\n\
- Ganti penjelasan perasaan langsung ('ia merasa kecewa') dengan perbuatan, benda, jam, atau cuaca yang sudah ada di draft.\n\
- Hapus kontras 'bukan sekadar X melainkan Y' dan kalimat penutup mic-drop.\n\
- Buang tanda pisah panjang, emoji, dan sisa format markdown.\n\n\
Keluarkan hanya teks cerita hasil edit."
    )
}

pub fn rewrite_user(text: &str) -> String {
    format!("Draft:\n\n{}\n\nKembalikan versi hasil edit, tanpa komentar apa pun.", text)
}
