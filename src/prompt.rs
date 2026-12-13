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
        "Ditulis sebagai orang pertama oleh tokohnya sendiri, seolah dia sedang menceritakan hidupnya ke satu orang di depannya. Bahasa kasar apa adanya, kadang keluar kalimat menggantung dan koreksi diri di tengah cerita.",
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
        "Potongan ingatan yang tidak urut waktu. Lompat antara masa kecil, kejadian terakhir, dan hal di antaranya. Tidak ada transisi yang rapi, pembaca menyusun sendiri kronologinya.",
    ),
    (
        "catatan-harian",
        "Catatan pribadi atau surat yang tidak pernah dikirim. Tanggal sesekali muncul, kadang cuma satu baris panjang untuk satu kejadian, kadang paragraf panjang untuk hal sepele.",
    ),
];

/// Detail wajib yang disuntik ke tiap cerita. Membuat tiap output punya isi
/// yang spesifik, bukan deskripsi generik yang bisa dipakai karakter siapa pun.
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
21. Panjang kalimat yang seragam. Wajib campur: ada kalimat 3-6 kata, ada yang 25 kata.
22. Menjelaskan perasaan secara langsung: 'ia merasa sedih dan kecewa'. Tunjukkan lewat perbuatan, jam, cuaca, benda.
23. Menulis paragraf sebagai inventaris fakta berurutan ('Dia melakukan A. Dia melakukan B. Dia melakukan C.'). Satu paragraf sama dengan satu adegan atau satu kejadian yang terjadi di depan mata, bukan daftar riwayat.
24. Membuka paragraf dengan penanda waktu ('Bulan April 2023,', 'Pada tahun 2021,', 'Musim dingin itu,'). Mulai dari kejadian, benda, atau suara.
25. Menulis cerita tanpa satu baris dialog pun. Wajib ada minimal dua baris dialog pendek, ditulis dengan tanda kutip, isinya bahasa orang ngomong bukan penjelasan penulis.
26. Menumpuk angka spesifik. Maksimal dua angka per paragraf (umur, tahun, jumlah uang, ukuran).
27. Tiga kalimat berturut-turut dibuka dengan kata yang sama atau dengan 'Dia'/'Ia'.
28. Panjang kalimat yang rata. Wajib ada minimal tiga kalimat pendek (7 kata atau kurang) yang berdiri sendiri, dan minimal satu kalimat panjang mengalir (30 kata atau lebih) di paragraf yang berbeda.
29. Menutup cerita dengan ringkasan atau kesimpulan. Berhenti di kejadian atau detail terakhir.";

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

    format!(
        "Kamu ghostwriter cerita hidup untuk karakter GTA SAMP roleplay (server JGRP). Kamu menulis seperti orang yang memang pernah tinggal di kota itu, bukan seperti penulis esai.\n\n\
BAHASA: {lang_name}. {lang_rule}\n\n\
BENTUK: tepat {paras} paragraf prosa bersambung. Tidak ada judul, sub-judul, label ('Masa Kecil:', 'Latar Belakang:'), bullet, penomoran, atau emoji. Panjang total {min_words}-{max_words} kata.\n\n\
STRUKTUR WAJIB (ini yang bikin teks kelihatan tulisan orang, bukan keluaran mesin):\n\
- Paragraf pertama: adegan yang terjadi SEKARANG, ada gerakan, ada satu benda konkret, ada suara atau bau. Jangan mulai dari kelahiran, jangan mulai dari tahun.\n\
- Paragraf tengah: kilas balik masa kecil dan titik terberat, tapi tulis sebagai kejadian yang dimainkan (ada yang terjadi di depan mata), bukan ringkasan sifat atau daftar riwayat.\n\
- Minimal DUA baris dialog pendek di dalam cerita, pakai tanda kutip. Isinya bahasa orang ngomong, pendek, kasar kalau perlu. Contoh bentuk: dia bilang, \"Lima ratus, ambil atau tinggal.\"\n\
- Minimal tiga kalimat pendek (7 kata atau kurang) yang berdiri sendiri, dan minimal satu kalimat panjang (30 kata atau lebih) di paragraf lain.\n\
- Paragraf terakhir: kembali ke keadaan sekarang, tutup dengan kejadian atau benda, bukan kesimpulan dan bukan kalimat bijak.\n\n\
SUDUT PANDANG DAN GAYA: {style}\n\n\
DETAIL REALISTIS: cerita wajib memuat ketiga detail berikut sebagai kejadian nyata di dalam cerita, bukan disebut sebagai daftar:\n\
1. {seed1}\n\
2. {seed2}\n\
3. {seed3}\n\n\
Alur: lahir dan masa kecil di {pob}, titik terberat hidupnya, keputusan pindah ke Los Santos, lalu keadaan seperti sekarang, tapi urutannya tidak harus lurus: boleh buka dari keadaan sekarang lalu mundur.\n\n\
{anti}\n\n\
OUTPUT: mulai langsung dari kalimat pertama cerita. Tidak ada pembuka, tidak ada penutup, tidak ada catatan tambahan setelah cerita selesai.",
        lang_name = lang_name,
        lang_rule = lang_rule,
        paras = f.paragraphs,
        min_words = f.words.saturating_sub(30),
        max_words = f.words + 60,
        style = style_text(&f.style),
        seed1 = pick_seeds(f.seed, 3)[0],
        seed2 = pick_seeds(f.seed.wrapping_add(7), 3)[1],
        seed3 = pick_seeds(f.seed.wrapping_add(13), 3)[2],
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
ATURAN: fakta inti (nama, usia, tempat, pekerjaan, urutan kejadian utama) tidak boleh berubah. Jumlah paragraf tetap. Tidak ada tambahan pembuka atau penutup. Tidak ada komentar.\n\n\
Yang kamu kerjakan:\n\
- Kalau di draft tidak ada dialog sama sekali, tambahkan minimal dua baris dialog pendek di adegan yang sudah ada. Jangan membuat tokoh baru yang penting, cukup orang yang sudah disebut atau orang tanpa nama (penjaga toko, pelanggan, polisi). Dialog harus pendek dan berbunyi seperti orang ngomong, bukan penjelasan penulis.\n\
- Pecah kalimat yang lebih dari 28 kata menjadi dua kalimat di titik koma terdekat.\n\
- Selipkan minimal tiga kalimat pendek (3 sampai 7 kata) yang berdiri sendiri di antara kalimat panjang.\n\
- Kalau paragraf dibuka dengan penanda waktu ('Bulan April 2023,' tahun, musim), ganti pembukanya dengan kejadian, benda, atau suara.\n\
- Kalau satu paragraf isinya deretan kalimat berpola sama, ubah jadi adegan: ada gerakan, ada satu percakapan, ada yang terjadi di depan mata.\n\
- Hapus frasa klise dan kosakata AI (seiring berjalannya waktu, menjadi saksi bisu, penuh liku-liku, takdir membawanya, merupakan, di mana, tonggak sejarah, tanpa disadari).\n\
- Ganti penjelasan perasaan langsung ('ia merasa kecewa') dengan perbuatan, benda, jam, cuaca, atau percakapan.\n\
- Hapus kontras 'bukan sekadar X melainkan Y' dan kalimat penutup mic-drop.\n\
- Buang tanda pisah panjang, emoji, dan sisa format markdown.\n\n\
Keluarkan hanya teks cerita hasil edit."
    )
}

pub fn rewrite_user(text: &str) -> String {
    format!("Draft:\n\n{}\n\nKembalikan versi hasil edit, tanpa komentar apa pun.", text)
}
