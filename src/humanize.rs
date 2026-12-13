//! Engine humanizer: port Rust dari pola "Signs of AI writing" (skill humanizer
//! / github.com/blader/humanizer) + tambahan klise khas CS JGRP Indonesia.
//!
//! Dua lapis kerja:
//!   1. rewrite()  - edit mekanis yang aman (unicode, dash, kutip keriting, emoji,
//!                   markdown, frasa klise, filler, copula avoidance).
//!   2. analyze()  - scan pola struktural yang TIDAK bisa diedit otomatis tanpa
//!                   merusak makna (triad, fragmentasi dramatis, pertanyaan retoris,
//!                   metapor paksa, otoritas pinjaman). Dilaporkan + sampel kalimat.

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Edit {
    pub label: &'static str,
    pub count: usize,
}

#[derive(Clone, Debug)]
pub struct Tell {
    pub id: u8,
    pub name: &'static str,
    pub group: &'static str,
    pub weight: u32,
    pub count: usize,
    pub samples: Vec<String>,
    pub fix: &'static str,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub score: u32,
    pub tells: Vec<Tell>,
    pub words: usize,
    pub paragraphs: usize,
    pub sentences: usize,
    pub avg_sentence_words: f64,
    pub burstiness: f64,
    pub type_token: f64,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Humanized {
    pub before: Report,
    pub text: String,
    pub after: Report,
    pub edits: Vec<Edit>,
}

// ---------------------------------------------------------------- metadata ---

/// (nama, grup, bobot, saran perbaikan). Bobot dipakai untuk skor: tiap temuan
/// mengurangi bobot x min(count,4) dari 100.
pub fn meta(id: u8) -> (&'static str, &'static str, u32, &'static str) {
    match id {
        1 => ("Kontras Not X but Y", "staging", 9, "Sebut poinnya langsung, buang kontras buatan."),
        2 => ("Kalimat penutup mic-drop", "staging", 7, "Hapus kalimat penutup pendek yang cuma menegaskan ulang."),
        3 => ("Kalimat bijak kosong", "staging", 8, "Ganti kalimat bijak dengan fakta spesifik."),
        4 => ("Run-up / pemanasan sebelum poin", "staging", 6, "Buang pembukanya, mulai dari isinya."),
        5 => ("Berdebat dengan lawan yang tak ada", "staging", 5, "Hapus bantahan yang tidak pernah muncul di teks."),
        6 => ("Triad dipaksa (3 item seragam)", "rhythm", 6, "Pakai jumlah item sesuai kebutuhan, bukan selalu 3."),
        7 => ("Pembuka kalimat berulang", "rhythm", 6, "Gabung kalimatnya atau ganti subjek."),
        8 => ("Em dash / en dash", "rhythm", 6, "Ganti dengan koma, titik, atau tanda kurung."),
        9 => ("Qualifier bertumpuk", "rhythm", 5, "Sisakan satu qualifier saja."),
        10 => ("Pasangan hyphen berlebihan", "rhythm", 4, "Hapus hyphen pada pasangan kata umum."),
        11 => ("Kalimat pasif / tanpa subjek", "rhythm", 4, "Sebut pelakunya kalau bikin kalimat lebih jelas."),
        12 => ("Kosakata AI / klise frasa", "inflasi", 7, "Ganti dengan kata biasa (lihat daftar di hasil rewrite)."),
        13 => ("Signifikansi digelembungkan", "inflasi", 7, "Simpan faktanya, buang pengagungan maknanya."),
        14 => ("Koneksi frasa yang kabur", "inflasi", 4, "Sebut hubungannya kalau kamu tahu."),
        15 => ("Frasa -ing / 'yang menunjukkan' dangkal", "inflasi", 6, "Simpan hanya yang didukung isi cerita."),
        16 => ("Bahasa jualan / promosi", "inflasi", 5, "Sebut bendanya apa, bukan betapa menakjubkannya."),
        17 => ("Otoritas pinjaman (kata 'para ahli')", "inflasi", 5, "Sebut sumber nyata atau hapus klaimnya."),
        18 => ("Hindari 'adalah/is/has'", "inflasi", 6, "Pakai 'adalah', 'punya', 'ada'."),
        19 => ("Bold sebagai hiasan", "format", 4, "Hapus bold berlebih."),
        20 => ("Heading dekoratif / emoji", "format", 5, "Kalimat biasa, tanpa emoji dan penanda section."),
        21 => ("Kutip keriting", "format", 3, "Pakai kutip lurus."),
        22 => ("Sisa balasan chatbot", "leftover", 9, "Buang wrapper chatbot, sisakan isinya."),
        23 => ("Disclaimer batas pengetahuan", "leftover", 7, "Hapus, langsung ke isi cerita."),
        24 => ("Heading diulang di kalimat pertama", "leftover", 5, "Biarkan heading yang bekerja."),
        25 => ("Menulis tentang dokumennya, bukan isinya", "leftover", 6, "Tulis subjeknya, bukan proses pembuatannya."),
        26 => ("Menjelaskan ulang yang sudah jelas", "leftover", 4, "Buang pengulangan yang tidak menambah apa pun."),
        27 => ("Trope otoritas ('pada intinya')", "inflasi", 5, "Hapus frasa seremnya, ambil klaimnya."),
        28 => ("Signposting / pengumuman niat", "leftover", 6, "Hapus 'mari kita bahas', langsung tulis."),
        29 => ("Paragraf pembuka yang mengulang heading", "leftover", 4, "Hapus kalimat pemanasnya."),
        30 => ("Metafora dipaksakan", "rhythm", 6, "Kalau metafora tidak menambah arti, tulis yang literal."),
        31 => ("Fragmentasi dramatis / staccato", "rhythm", 7, "Kalimat dua-tiga kata untuk efek drama, satukan."),
        32 => ("Pertanyaan retoris langsung dijawab", "staging", 6, "State langsung, buang tanya-jawabnya."),
        33 => ("Tic pembuka kalimat", "rhythm", 5, "Buang 'Jadi,', 'Menariknya,', 'So,' di depan kalimat."),
        34 => ("Penutup yang menenangkan pembaca", "staging", 5, "Buang 'dan itu tidak apa-apa'."),
        35 => ("Klise khas CS JGRP (ID)", "inflasi", 6, "Ini frasa yang bikin CS generik dan gampang kena detektor."),
        36 => ("Pertanyaan retoris", "staging", 4, "Tanya tanpa jawaban di narasi meredam pacing."),
        37 => ("Tanpa dialog sama sekali", "struktur", 10, "Di CS forum ini normal, tidak wajib ditambah dialog. Yang perlu dicek cuma register bahasanya rata dari awal sampai akhir."),
        38 => ("Paragraf inventaris / kalimat berpola sama", "struktur", 8, "Satu paragraf = satu fase hidup atau satu kejadian besar. Yang masalah itu bentuk kalimatnya sama terus, bukan ringkasan kronologisnya."),
        39 => ("Kalimat kepanjangan menumpuk", "struktur", 6, "Pecah kalimat di atas 28 kata jadi dua. Engine sudah mecah otomatis yang ada koma sambungnya."),
        40 => ("Paragraf dibuka penanda waktu", "struktur", 5, "Satu-dua paragraf dibuka keterangan waktu itu normal buat CS forum. Yang dicek: jangan semua paragraf polanya sama."),
        41 => ("Ritme kalimat seragam", "struktur", 8, "Panjang kalimatnya rata banget dari awal sampai akhir. Variasikan sebagian secara alami, tidak perlu kuota kalimat pendek."),
        42 => ("Variasi kata rendah", "struktur", 5, "Ada kata yang diulang terlalu sering, ganti sebagian dengan kata yang lebih spesifik."),
        _ => ("Pola lain", "lain", 2, ""),
    }
}

// ------------------------------------------------------------- kosa kata AI ---

/// (dari, jadi, id pola). Urutan penting: frasa panjang duluan supaya tidak
/// termakan oleh entri yang lebih pendek.
const SUBS: &[(&str, &str, u8)] = &[
    // --- pattern 12: kosakata AI (EN) ---
    ("in order to", "to", 12),
    ("due to the fact that", "because", 12),
    ("at this point in time", "now", 12),
    ("in the event that", "if", 12),
    ("has the ability to", "can", 12),
    ("it is important to note that", "", 12),
    ("it should be noted that", "", 12),
    ("it is worth noting that", "", 12),
    ("needless to say,", "", 12),
    ("it is no secret that", "", 12),
    ("in today's world", "now", 12),
    ("when it comes to", "on", 12),
    ("in the realm of", "in", 12),
    ("a wide range of", "many", 12),
    ("the fact that", "that", 12),
    ("delve into", "get into", 12),
    ("delving into", "digging into", 12),
    ("a testament to", "proof of", 12),
    ("testament to", "proof of", 12),
    ("tapestry of", "mix of", 12),
    ("rich tapestry", "mix", 12),
    ("showcasing", "showing", 12),
    ("showcase", "show", 12),
    ("underscoring", "showing", 12),
    ("underscores", "shows", 12),
    ("underscore", "show", 12),
    ("fostering", "building", 12),
    ("foster", "build", 12),
    ("garnered", "got", 12),
    ("garner", "get", 12),
    ("interplay", "mix", 12),
    ("intricacies", "details", 12),
    ("intricate", "complicated", 12),
    ("enduring", "lasting", 12),
    ("enhance", "improve", 12),
    ("leverage", "use", 12),
    ("utilize", "use", 12),
    ("commence", "start", 12),
    ("ascertain", "find out", 12),
    ("seamless", "smooth", 12),
    ("additionally,", "also,", 12),
    ("moreover,", "and", 12),
    ("furthermore,", "and", 12),
    ("in conclusion,", "", 12),
    ("in summary,", "", 12),
    ("it's important to note that", "", 12),
    ("in essence,", "", 12),
    ("that being said,", "still,", 12),
    // --- pattern 12/35: klise Indonesia ---
    ("seiring berjalannya waktu", "perlahan", 35),
    ("seiring waktu berjalan", "perlahan", 35),
    ("seiring bertambahnya usia", "makin besar", 35),
    ("menjadi saksi bisu", "melihat langsung", 35),
    ("saksi bisu", "saksi", 35),
    ("lembaran baru", "awal baru", 35),
    ("tak terbayangkan", "sulit dipercaya", 35),
    ("tidak terbayangkan", "sulit dipercaya", 35),
    ("tak pernah terpikirkan", "tak pernah disangka", 35),
    ("tidak pernah terpikirkan", "tak pernah disangka", 35),
    ("kerasnya kehidupan", "hidup yang keras", 35),
    ("kerasnya hidup di kota", "hidup di kota", 35),
    ("penuh liku-liku", "penuh masalah", 35),
    ("mengukir sejarah", "", 35),
    ("tonggak sejarah", "titik balik", 35),
    ("takdir membawanya", "", 35),
    ("takdir mempertemukan", "", 35),
    ("takdir berkata lain", "", 35),
    ("tanpa disadari", "", 35),
    ("asam garam kehidupan", "kerasnya hidup", 35),
    ("suka duka kehidupan", "pasang surut hidup", 35),
    ("perlahan tapi pasti", "perlahan", 35),
    ("perlahan namun pasti", "perlahan", 35),
    ("tidak dapat dipungkiri", "", 35),
    ("tak dapat dipungkiri", "", 35),
    ("harus diakui bahwa", "", 35),
    ("bagaikan roda yang berputar", "", 35),
    ("pelangi setelah badai", "", 35),
    ("badai pasti berlalu", "", 35),
    ("menjadi pelajaran berharga", "", 35),
    ("pelajaran berharga baginya", "", 35),
    ("bak kisah dalam film", "", 35),
    ("seperti cerita dalam film", "", 35),
    ("dunia yang serba sulit", "dunia yang sulit", 35),
    ("dalam dunia yang serba", "di dunia yang", 35),
    ("tidak lain dan tidak bukan", "yaitu", 35),
    ("hidup ini bagaikan", "hidup ini seperti", 35),
    ("takdir telah menuliskan", "", 35),
    ("tuhan berkata lain", "nasib berkata lain", 35),
    ("di titik inilah hidupnya berubah", "sejak itu hidupnya berubah", 35),
    ("sejak saat itu, hidupnya berubah drastis", "sejak itu hidupnya berubah", 35),
    ("hidupnya berubah drastis", "hidupnya berubah", 35),
    ("mencari jati dirinya", "mencari tempatnya", 35),
    ("menemukan jati dirinya", "yakin siapa dirinya", 35),
    ("menemukan arti hidup", "tahu apa yang dia mau", 35),
    ("kota yang tak pernah tidur", "kota yang ramai terus", 35),
    ("jalanan yang kejam", "jalanan yang keras", 35),
    ("dunia hitam", "sisi gelap", 35),
    // --- pattern 18: hindari adalah/punya ---
    ("serves as a", "is a", 18),
    ("serves as an", "is an", 18),
    ("serves as", "is", 18),
    ("stands as a", "is a", 18),
    ("stands as", "is", 18),
    ("boasts a", "has a", 18),
    ("boasts an", "has an", 18),
    ("boasts over", "has over", 18),
    ("features a", "has a", 18),
    ("merupakan sebuah", "sebuah", 18),
    ("merupakan salah satu", "salah satu", 18),
    ("merupakan bentuk", "bentuk", 18),
    ("adalah merupakan", "adalah", 18),
    ("yaitu merupakan", "yaitu", 18),
    ("merupakan", "adalah", 18),
    // --- pattern 16: bahasa jualan ---
    ("nestled within", "in", 16),
    ("nestled in", "in", 16),
    ("in the heart of", "in", 16),
    ("breathtaking", "mengesankan", 16),
    ("renowned", "terkenal", 16),
    ("must-visit", "layak dikunjungi", 16),
    ("groundbreaking", "baru", 16),
    ("profound", "dalam", 16),
    ("exemplifies", "menunjukkan", 16),
    ("commitment to", "sungguh-sungguh soal", 16),
    // --- pattern 13: signifikansi digelembungkan ---
    ("marking a pivotal moment", "a turning point", 13),
    ("marking a pivotal", "a key", 13),
    ("menandai momen penting", "titik balik", 13),
    ("momen bersejarah", "momen penting", 13),
    ("menjadi bukti nyata bahwa", "", 13),
    ("merupakan sebuah bukti", "jadi bukti", 13),
    ("menunjukkan betapa pentingnya", "", 13),
    ("hal ini menunjukkan bahwa", "", 13),
    ("setting the stage for", "leading to", 13),
    ("evolving landscape", "perubahan", 13),
    ("indelible mark", "jejak", 13),
    ("deeply rooted in", "berakar di", 13),
    ("plays a crucial role", "penting", 13),
    ("memainkan peran penting", "penting", 13),
    ("berperan penting dalam", "penting buat", 13),
    ("the future looks bright", "the plan is to keep going", 13),
    ("exciting times lie ahead", "", 13),
    ("masa depan cerah", "masa depan belum jelas", 13),
    // --- pattern 8: dash ---
    (" -- ", ", ", 8),
    ("--", ", ", 8),
    (" - ", ", ", 8),
    ("\u{2014}\u{2014}", ", ", 8),
    ("\u{2014}", ", ", 8),
    ("\u{2013}", ", ", 8),
    // --- pattern 21: kutip keriting ---
    ("\u{2018}", "'", 21),
    ("\u{2019}", "'", 21),
    ("\u{201C}", "\"", 21),
    ("\u{201D}", "\"", 21),
    // --- pattern 9: qualifier bertumpuk ---
    ("could potentially possibly", "could", 9),
    ("might possibly", "might", 9),
    ("could possibly", "could", 9),
    ("agak sedikit", "agak", 9),
    ("mungkin bisa jadi", "bisa jadi", 9),
    ("kurang lebih sekitar", "sekitar", 9),
    ("sangat amat", "sangat", 9),
    // --- pattern 27: trope otoritas ---
    ("at its core,", "", 27),
    ("at its core", "", 27),
    ("the real question is", "the question is", 27),
    ("what really matters is", "what matters is", 27),
    ("in reality,", "", 27),
    ("pada intinya,", "intinya,", 27),
    ("pada hakikatnya", "", 27),
    ("pada dasarnya", "", 27),
    ("di balik semua itu", "", 27),
    ("yang paling penting adalah", "yang menentukan", 27),
    ("dengan kata lain", "", 27),
    ("dalam hal ini", "", 27),
    ("alhasil,", "", 27),
    ("akhir kata,", "", 27),
    ("sebagai kesimpulan,", "", 27),
    ("demikianlah", "", 27),
    // --- pattern 24: heading diulang ---
    ("sebagai kesimpulan akhir", "", 24),
    // --- pattern 25: nulis tentang dokumennya ---
    ("berikut adalah cerita tentang", "", 25),
    ("cerita ini ditulis", "", 25),
    ("pada cerita kali ini", "", 25),
    ("dalam cerita ini akan", "", 25),
    ("this story was written", "", 25),
    // --- pattern 26: penjelasan ulang ---
    ("seperti yang sudah disebutkan", "", 26),
    ("seperti yang telah dijelaskan", "", 26),
    ("as mentioned earlier", "", 26),
    // --- pattern 10: hyphen pasangan umum ---
    ("high-quality", "high quality", 10),
    ("data-driven", "data driven", 10),
    ("long-term", "jangka panjang", 10),
    ("real-time", "waktu nyata", 10),
    ("well-known", "terkenal", 10),
    ("cross-functional", "lintas fungsi", 10),
    ("day-to-day", "harian", 10),
    ("twenty-four", "dua puluh empat", 10),
    ("thirty-two", "tiga puluh dua", 10),
    ("one-bedroom", "satu kamar", 10),
];

// Kalimat penutup mic-drop: dibuang kalau kalimatnya pendek.
const CLOSERS: &[&str] = &[
    "let that sink in",
    "that is the real win",
    "that's the real win",
    "that is what matters",
    "that's what matters",
    "it just works",
    "and that is the point",
    "itulah hidup",
    "begitulah hidup",
    "hidup terus berjalan",
    "dan hidup pun berjalan",
    "itu yang membuatnya berarti",
    "demikianlah hidup",
    "hanya waktu yang bisa menjawab",
    "hanya dia yang tahu",
    "hanya ia yang tahu",
    "yang penting adalah",
    "dan itulah yang terjadi",
    "itu yang terpenting",
    "yang tersisa hanyalah",
    "sekian ceritanya",
    "begitu saja",
    "tak ada yang lain",
    "dan itu cukup",
];

const KICKERS: &[&str] = &[
    "and that's okay",
    "and that is okay",
    "and that's fine",
    "there's nothing wrong with that",
    "you're not alone",
    "dan itu tidak apa-apa",
    "dan itu wajar",
    "itu wajar saja",
    "tidak ada yang salah dengan itu",
    "kamu tidak sendiri",
    "kamu bukan satu-satunya",
    "tidak perlu malu",
];

const SIGNPOSTS: &[&str] = &[
    "let's dive in",
    "let's explore",
    "let's break this down",
    "here's what you need to know",
    "now let's look at",
    "without further ado",
    "mari kita bahas",
    "mari kita simak",
    "mari kita telusuri",
    "biar saya jelaskan",
    "yuk simak",
    "berikut penjelasannya",
    "kita mulai dari",
    "perlu kamu tahu bahwa",
];

const CHATBOT: &[&str] = &[
    "tentu, berikut",
    "tentu, ini",
    "tentu! ini",
    "baik, berikut",
    "berikut adalah cerita",
    "berikut ceritanya",
    "ini ceritanya",
    "semoga membantu",
    "semoga bermanfaat",
    "i hope this helps",
    "let me know if",
    "great question",
    "sure, here",
    "apakah kamu ingin",
    "jika kamu butuh",
    "di bawah ini adalah",
    "tentu, saya akan",
    "berikut adalah riwayat",
    "berikut riwayat hidup",
];

const DISCLAIMERS: &[&str] = &[
    "sejauh yang saya tahu",
    "berdasarkan informasi yang tersedia",
    "sejauh pengetahuan saya",
    "as of my last update",
    "while specific details are limited",
    "informasi yang saya miliki terbatas",
    "saya tidak memiliki akses",
    "sebagai model bahasa",
    "perlu diingat bahwa saya",
    "berdasarkan data yang ada",
];

const BORROWED: &[&str] = &[
    "para ahli",
    "menurut para ahli",
    "banyak orang bilang",
    "banyak orang mengatakan",
    "orang-orang bilang",
    "katanya sih",
    "menurut sumber terpercaya",
    "experts believe",
    "experts say",
    "studies show",
    "many people say",
    "it is widely known",
    "sebagaimana diketahui umum",
    "sudah menjadi rahasia umum",
];

const VAGUE_LINK: &[&str] = &[
    "associated with",
    "in connection with",
    "in relation to",
    "berkaitan dengan",
    "berhubungan dengan",
    "terkait dengan hal",
];

const SHALLOW_ING: &[&str] = &[
    "showing that",
    "reflecting the",
    "symbolizing",
    "highlighting the",
    "emphasizing the",
    "contributing to",
    "ensuring that",
    "yang menunjukkan bahwa",
    "yang menggambarkan bahwa",
    "yang mencerminkan",
    "yang menegaskan bahwa",
    "sekaligus menunjukkan",
    "yang sekaligus",
];

const METAPHOR: &[&str] = &["bagaikan", "bagai ", "laksana", "seumpama", "seperti roda", "ibarat"];

const OPENER_TICS: &[&str] = &[
    "so, ",
    "look, ",
    "jadi, ",
    "menariknya, ",
    "pentingnya, ",
    "penting untuk dicatat, ",
    "pada akhirnya, ",
    "yang jelas, ",
    "ibaratnya, ",
    "notably, ",
    "importantly, ",
    "crucially, ",
    "ultimately, ",
    "interestingly, ",
    "essentially, ",
];

const HEADER_WORDS: &[&str] = &[
    "masa kecil",
    "kehidupan awal",
    "awal kehidupan",
    "latar belakang",
    "background",
    "profil",
    "profil singkat",
    "nama",
    "umur",
    "usia",
    "pekerjaan",
    "plot",
    "ending",
    "kesimpulan",
    "kesimpulannya",
    "pendahuluan",
    "konflik",
    "resolusi",
    "epilog",
    "prolog",
    "analisis",
    "bab",
    "chapter",
    "early life",
    "background:",
    "introduction",
    "conclusion",
];

// ------------------------------------------------------------------ helpers ---

fn in_ranges(c: char, ranges: &[(u32, u32)]) -> bool {
    let u = c as u32;
    ranges.iter().any(|&(a, b)| u >= a && u <= b)
}

const INVISIBLE: &[(u32, u32)] = &[
    (0x00AD, 0x00AD),
    (0x034F, 0x034F),
    (0x061C, 0x061C),
    (0x115F, 0x1160),
    (0x17B4, 0x17B5),
    (0x180B, 0x180F),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFE00, 0xFE0F),
    (0x3164, 0x3164),
    (0xFFA0, 0xFFA0),
    (0xFFF9, 0xFFFB),
];

const SPACE_HG: &[(u32, u32)] = &[
    (0x00A0, 0x00A0),
    (0x1680, 0x1680),
    (0x2000, 0x200A),
    (0x202F, 0x202F),
    (0x205F, 0x205F),
    (0x3000, 0x3000),
];

const EMOJI: &[(u32, u32)] = &[
    (0x1F000, 0x1FAFF),
    (0x2600, 0x27BF),
    (0x2B00, 0x2BFF),
    (0x2190, 0x21FF),
    (0x25AA, 0x25FE),
    (0x24C2, 0x24C2),
    (0x2049, 0x2049),
    (0x203C, 0x203C),
    (0x2934, 0x2935),
    (0x3030, 0x3030),
    (0x303D, 0x303D),
    (0x3297, 0x3299),
];

/// Bersihkan penanda tak terlihat (watermark zero-width, spasi homoglyph,
/// kutip keriting, elipsis unicode). Ini lapisan yang sama dengan "Layer A" di
/// versi lama, tapi lebih lengkap.
pub fn norm_unicode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if in_ranges(c, INVISIBLE) {
            continue;
        }
        if in_ranges(c, SPACE_HG) {
            out.push(' ');
            continue;
        }
        match c {
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' => out.push('\''),
            '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' => out.push('"'),
            '\u{2026}' => out.push_str("..."),
            _ => out.push(c),
        }
    }
    out
}

fn strip_emoji(s: &str) -> (String, usize) {
    let mut out = String::with_capacity(s.len());
    let mut n = 0usize;
    for c in s.chars() {
        if in_ranges(c, EMOJI) {
            n += 1;
        } else {
            out.push(c);
        }
    }
    (out, n)
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

fn boundary_ok(hay: &[u8], start: usize, len: usize, needle: &[u8]) -> bool {
    if needle[0].is_ascii_alphanumeric() && start > 0 && is_word_byte(hay[start - 1]) {
        return false;
    }
    let end = start + len;
    let last = needle[len - 1];
    if last.is_ascii_alphanumeric() && end < hay.len() && is_word_byte(hay[end]) {
        return false;
    }
    true
}

pub fn find_ci(hay: &str, needle: &str) -> Option<usize> {
    let h = hay.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    let first = n[0].to_ascii_lowercase();
    let mut i = 0;
    while i + n.len() <= h.len() {
        if h[i].to_ascii_lowercase() == first
            && (0..n.len()).all(|j| h[i + j].to_ascii_lowercase() == n[j].to_ascii_lowercase())
        {
            return Some(i);
        }
        i += 1;
    }
    None
}

#[allow(dead_code)]
pub fn contains_ci(hay: &str, needle: &str) -> bool {
    find_ci(hay, needle).is_some()
}

fn count_ci(hay: &str, needle: &str) -> usize {
    let mut n = 0;
    let mut pos = 0usize;
    while pos < hay.len() {
        match find_ci(&hay[pos..], needle) {
            Some(i) => {
                n += 1;
                pos += i + needle.len().max(1);
            }
            None => break,
        }
    }
    n
}

/// Ganti semua kemunculan `needle` (case-insensitive, sadar batas kata) dengan
/// `repl`. Mengembalikan teks baru + jumlah penggantian.
pub fn replace_ci(text: &str, needle: &str, repl: &str) -> (String, usize) {
    if needle.is_empty() {
        return (text.to_string(), 0);
    }
    let n = needle.as_bytes();
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut count = 0usize;
    while i < bytes.len() {
        if i + n.len() <= bytes.len() {
            let matched = bytes[i].to_ascii_lowercase() == n[0].to_ascii_lowercase()
                && (0..n.len())
                    .all(|j| bytes[i + j].to_ascii_lowercase() == n[j].to_ascii_lowercase());
            if matched && boundary_ok(bytes, i, n.len(), n) {
                out.push_str(repl);
                i += n.len();
                count += 1;
                continue;
            }
        }
        let ch_len = utf8_len(bytes[i]);
        out.push_str(&text[i..i + ch_len]);
        i += ch_len;
    }
    (out, count)
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

fn split_sentences(par: &str) -> Vec<String> {
    let chars: Vec<char> = par.chars().collect();
    let n = chars.len();
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c == '"' {
            in_q = !in_q;
        }
        cur.push(c);
        let term = c == '.' || c == '!' || c == '?';
        if term && !in_q {
            let next = if i + 1 < n { Some(chars[i + 1]) } else { None };
            match next {
                None => {
                    out.push(std::mem::take(&mut cur));
                }
                Some(' ') => {
                    cur.push(' ');
                    out.push(std::mem::take(&mut cur));
                    i += 1;
                }
                _ => {}
            }
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn words_of(s: &str) -> Vec<String> {
    s.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

fn sentence_body(s: &str) -> String {
    s.trim()
        .trim_end_matches(['.', '!', '?', ' '])
        .trim()
        .to_string()
}

fn has_quote(s: &str) -> bool {
    s.contains('"') || s.contains('\'')
}

fn starts_with_ci(s: &str, prefix: &str) -> bool {
    let t = s.trim_start();
    if t.len() < prefix.len() {
        return false;
    }
    t.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
}

fn cap_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn sample_of(s: &str) -> String {
    let t = s.trim();
    let cut: String = t.chars().take(110).collect();
    if t.chars().count() > 110 {
        format!("{}...", cut)
    } else {
        cut
    }
}

// ------------------------------------------------------------------ rewrite ---

struct Acc {
    counts: HashMap<u8, usize>,
    samples: HashMap<u8, Vec<String>>,
}

impl Acc {
    fn new() -> Self {
        Acc {
            counts: HashMap::new(),
            samples: HashMap::new(),
        }
    }
    fn bump(&mut self, id: u8, n: usize, sample: &str) {
        if n == 0 {
            return;
        }
        *self.counts.entry(id).or_insert(0) += n;
        let e = self.samples.entry(id).or_default();
        if e.len() < 3 {
            e.push(sample_of(sample));
        }
    }
}

/// Pass 1: pembersihan mekanis + penggantian frasa klise. Aman dijalankan
/// tanpa mengubah makna cerita.
pub fn rewrite(input: &str) -> (String, Vec<Edit>, HashMap<u8, usize>, HashMap<u8, Vec<String>>) {
    let mut acc = Acc::new();

    // 1. penanda tak terlihat + kutip keriting
    let (mut t, curly) = {
        let before = input.to_string();
        let after = norm_unicode(input);
        let n = before
            .chars()
            .filter(|c| matches!(c, '\u{2018}' | '\u{2019}' | '\u{201C}' | '\u{201D}'))
            .count();
        (after, n)
    };
    acc.bump(21, curly, "kutip keriting dinormalisasi");

    // 2. emoji + bullet + bold + code fence + heading markdown
    let (t2, emoji) = strip_emoji(&t);
    t = t2;
    acc.bump(20, emoji, "emoji dihapus");
    let mut md = 0usize;
    {
        let mut out = String::with_capacity(t.len());
        for line in t.lines() {
            let mut l = line.trim_end().to_string();
            let bold_before = count_ci(&l, "**") * 2 + count_ci(&l, "__") * 2;
            l = l.replace("**", "").replace("__", "").replace("`", "");
            md += bold_before;
            let trimmed = l.trim_start();
            let lead_bullet = trimmed.starts_with("- ")
                || trimmed.starts_with("* ")
                || trimmed.starts_with("> ")
                || trimmed.starts_with("• ");
            let lead_head = trimmed.starts_with("# ");
            let lead_num = {
                let mut it = trimmed.chars();
                let mut digits = 0usize;
                let mut ok = false;
                while let Some(c) = it.next() {
                    if c.is_ascii_digit() {
                        digits += 1;
                    } else if c == '.' || c == ')' {
                        ok = digits > 0 && (it.clone().next() == Some(' '));
                        break;
                    } else {
                        break;
                    }
                }
                ok
            };
            if lead_bullet || lead_head || lead_num {
                let cut = if lead_head { 2 } else { 2 };
                l = trimmed[cut.min(trimmed.len())..].to_string();
                md += 1;
            }
            out.push_str(&l);
            out.push('\n');
        }
        t = out.trim_end().to_string();
    }
    acc.bump(19, md, "bold/bullet/markdown dibersihkan");

    // 3. baris heading dekoratif ("Masa Kecil:", "Bab 2:", "Profil Singkat:")
    let mut heads = 0usize;
    {
        let mut keep: Vec<String> = Vec::new();
        for line in t.lines() {
            let l = line.trim();
            let low = l.to_lowercase();
            let is_head = l.ends_with(':')
                && words_of(l).len() <= 4
                && HEADER_WORDS.iter().any(|h| {
                    if !low.starts_with(h) {
                        return false;
                    }
                    if low.len() == h.len() {
                        return true;
                    }
                    let b = low.as_bytes()[h.len()];
                    b == b' ' || b == b':'
                });
            if is_head {
                heads += 1;
            } else {
                keep.push(line.to_string());
            }
        }
        t = keep.join("\n");
    }
    acc.bump(20, heads, "label section dihapus");

    // 4. pass kalimat (putaran pertama): buang wrapper chatbot, disclaimer,
    //    signposting, penutup mic-drop, kicker, pertanyaan retoris.
    t = sentence_pass(&t, &mut acc);

    // 5. penggantian frasa klise / kosakata AI. Setelah ini bisa muncul pola
    //    kalimat baru (contoh: "Tentu, berikut adalah X" jadi "Tentu, X"),
    //    jadi pass kalimat dijalankan sekali lagi di bawah.
    let mut label_counts: HashMap<&'static str, usize> = HashMap::new();
    for (from, to, id) in SUBS {
        let (nt, n) = replace_ci(&t, from, to);
        if n > 0 {
            t = nt;
            acc.bump(*id, n, from);
            *label_counts.entry(from).or_insert(0) += n;
        }
    }
    t = sentence_pass(&t, &mut acc);

    // 6. pecah kalimat kepanjangan tepat sebelum kata sambung setelah koma.
    //    Aman karena hasil potongannya tetap klausa lengkap, dan ini yang
    //    langsung menaikkan burstiness (sinyal nomor satu buat detektor).
    {
        let (split_text, split_n) = split_long_sentences(&t);
        t = split_text;
        if split_n > 0 {
            *label_counts.entry("kalimat panjang dipecah").or_insert(0) += split_n;
        }
    }

    // 7. rapikan tanda baca & spasi sisa
    t = tidy(&t);

    let mut edits: Vec<Edit> = Vec::new();
    for (k, v) in label_counts.into_iter() {
        edits.push(Edit { label: k, count: v });
    }
    edits.sort_by(|a, b| b.count.cmp(&a.count));
    (t, edits, acc.counts.clone(), acc.samples.clone())
}

/// Pass tingkat kalimat: buang wrapper chatbot, disclaimer, signposting,
/// penutup mic-drop, kicker, dan pertanyaan retoris pendek. Kalimat yang memuat
/// dialog tidak pernah dibuang, karena dialog sudah terasa manusiawi.
fn sentence_pass(t: &str, acc: &mut Acc) -> String {
    let paras: Vec<String> = t.split("\n\n").map(|p| p.to_string()).collect();
    let mut out_paras: Vec<String> = Vec::new();
    for p in paras {
        let sents = split_sentences(&p);
        let mut kept: Vec<String> = Vec::new();
        for s in sents {
            let body = sentence_body(&s);
            let low = body.to_lowercase();
            let wc = words_of(&body).len();
            let quoted = has_quote(&s);
            let mut drop_id: u8 = 0;

            if !quoted && wc > 0 {
                if CHATBOT.iter().any(|c| low.starts_with(c)) {
                    drop_id = 22;
                } else if wc <= 6
                    && ["tentu,", "baik,", "oke,", "siap,", "bisa,"]
                        .iter()
                        .any(|p| low.starts_with(p))
                {
                    drop_id = 22;
                } else if DISCLAIMERS.iter().any(|c| low.contains(c)) {
                    drop_id = 23;
                } else if SIGNPOSTS.iter().any(|c| low.starts_with(c)) {
                    drop_id = 28;
                } else if KICKERS.iter().any(|c| low.starts_with(c) || low == *c) {
                    drop_id = 34;
                } else if wc <= 9 && CLOSERS.iter().any(|c| low.starts_with(c) || low == *c) {
                    drop_id = 2;
                } else if s.trim_end().ends_with('?') && wc <= 12 {
                    drop_id = 32;
                } else if starts_with_ci(&body, "demikianlah") {
                    drop_id = 27;
                }
            }

            if drop_id != 0 {
                acc.bump(drop_id, 1, &body);
                continue;
            }

            // tic pembuka: buang kata pembukanya, sisakan isi kalimatnya
            let mut s2 = s.clone();
            if !quoted && wc > 3 {
                for tic in OPENER_TICS {
                    if starts_with_ci(&body, tic) {
                        let rest = body[tic.len().min(body.len())..].trim_start();
                        if !rest.is_empty() {
                            s2 = format!("{}. ", cap_first(rest));
                            s2 = s2.trim_end().to_string();
                            acc.bump(33, 1, &body);
                        }
                        break;
                    }
                }
            }
            kept.push(s2);
        }
        let joined: String = kept.join("");
        let joined = joined.trim().to_string();
        if !joined.is_empty() {
            out_paras.push(joined);
        }
    }
    out_paras.join("\n\n")
}


/// Pecah kalimat kepanjangan tepat sebelum kata sambung yang didahului koma.
/// Dipotong di situ karena klausa keduanya tetap lengkap, jadi maknanya tidak
/// berubah, tapi panjang kalimatnya jadi bervariasi.
fn split_long_sentences(t: &str) -> (String, usize) {
    const CONN: &[&str] = &[
        "dan ", "lalu ", "kemudian ", "sementara ", "tetapi ", "tapi ", "namun ", "sedangkan ",
        "sehingga ", "karena ", "meskipun ", "walaupun ", "sambil ", "ketika ", "setelah ",
        "sebelum ", "sejak ", "bahkan ", "malahan ", "tanpa ", "padahal ", "lantas ", "akhirnya ",
        "malah ", "yang kemudian ",
    ];
    let mut out: Vec<String> = Vec::new();
    let mut n = 0usize;
    for p in t.split("\n\n") {
        let mut rebuilt = String::new();
        for s in split_sentences(p) {
            let body = sentence_body(&s);
            let wc = words_of(&body).len();
            if wc <= 28 || has_quote(&s) {
                rebuilt.push_str(&s);
                continue;
            }
            let lower = body.to_lowercase();
            let mut best: Option<usize> = None;
            let mut best_dist = usize::MAX;
            let mut search = 0usize;
            while search < lower.len() {
                let rel = match lower[search..].find(", ") {
                    Some(r) => r,
                    None => break,
                };
                let comma = search + rel;
                let after = comma + 2;
                let tail = &lower[after..];
                if CONN.iter().any(|c| tail.starts_with(c)) {
                    let p1 = words_of(&body[..comma]).len();
                    let p2 = words_of(&body[after..]).len();
                    if p1 >= 5 && p2 >= 5 {
                        let dist = (comma as i64 - (body.len() / 2) as i64).unsigned_abs() as usize;
                        if dist < best_dist {
                            best_dist = dist;
                            best = Some(comma);
                        }
                    }
                }
                search = after;
            }
            match best {
                Some(comma) => {
                    let term = s
                        .trim_end()
                        .chars()
                        .last()
                        .filter(|c| matches!(c, '.' | '!' | '?'))
                        .unwrap_or('.');
                    let part1 = body[..comma].trim_end().to_string();
                    let part2 = cap_first(body[comma + 2..].trim_start());
                    rebuilt.push_str(&part1);
                    rebuilt.push_str(". ");
                    rebuilt.push_str(part2.trim_end_matches(['.', '!', '?', ' ']));
                    rebuilt.push(term);
                    rebuilt.push(' ');
                    n += 1;
                }
                None => rebuilt.push_str(&s),
            }
        }
        out.push(rebuilt.trim().to_string());
    }
    (out.join("\n\n"), n)
}

fn tidy(t: &str) -> String {
    let mut s = t.to_string();
    loop {
        let before = s.clone();
        s = s.replace("  ", " ");
        s = s.replace(" ,", ",");
        s = s.replace(" .", ".");
        s = s.replace(" !", "!");
        s = s.replace(" ?", "?");
        s = s.replace(",,", ",");
        s = s.replace(",.", ".");
        s = s.replace(",.", ".");
        s = s.replace("..", ".");
        s = s.replace(" .", ".");
        s = s.replace(" ,", ",");
        s = s.replace("( ", "(");
        s = s.replace(" )", ")");
        // buang kata sambung yang menggantung di ujung kalimat gara-gara frasa
        // klise yang dihapus ("seorang pejuang yang." jadi "seorang pejuang.")
        for (a, b) in [
            (" yang.", "."),
            (" yang,", ","),
            (" dan.", "."),
            (" dan,", ","),
            (" bahwa.", "."),
            (" bahwa,", ","),
            (" dengan.", "."),
            (" untuk.", "."),
            (" oleh.", "."),
            (" ke.", "."),
            (" di.", "."),
        ] {
            s = s.replace(a, b);
        }
        if s == before {
            break;
        }
    }
    // rapikan awal kalimat yang jadi huruf kecil gara-gara penghapusan frasa
    let mut out = String::with_capacity(s.len());
    let mut new_sentence = true;
    let mut in_q = false;
    for c in s.chars() {
        if c == '"' {
            in_q = !in_q;
        }
        if new_sentence && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            new_sentence = false;
            continue;
        }
        if c != ' ' && c != '\n' {
            new_sentence = false;
        }
        out.push(c);
        if (c == '.' || c == '!' || c == '?') && !in_q {
            new_sentence = true;
        }
        if c == '\n' {
            new_sentence = true;
        }
    }
    let mut lines: Vec<String> = out.split('\n').map(|l| l.trim_end().to_string()).collect();
    lines.retain(|l| !l.trim().is_empty() || true);
    let mut res = String::new();
    let mut blanks = 0;
    for l in lines {
        if l.trim().is_empty() {
            blanks += 1;
            if blanks > 1 {
                continue;
            }
        } else {
            blanks = 0;
        }
        res.push_str(&l);
        res.push('\n');
    }
    res.trim().to_string()
}

// ------------------------------------------------------------------- analyze ---

/// Pass 2: scan semua pola, tanpa mengubah teks. Dipakai untuk laporan
/// sebelum/sesudah dan untuk memberi tahu bagian mana yang harus diedit manual.
pub fn analyze(input: &str) -> Report {
    let text = norm_unicode(input);
    let paras: Vec<&str> = text
        .split('\n')
        .filter(|l| !l.trim().is_empty())
        .collect();
    let mut all_sents: Vec<String> = Vec::new();
    for p in &paras {
        all_sents.extend(split_sentences(p));
    }

    let mut counts: HashMap<u8, usize> = HashMap::new();
    let mut samples: HashMap<u8, Vec<String>> = HashMap::new();
    let bump = |counts: &mut HashMap<u8, usize>,
                samples: &mut HashMap<u8, Vec<String>>,
                id: u8,
                s: &str| {
        *counts.entry(id).or_insert(0) += 1;
        let e = samples.entry(id).or_default();
        if e.len() < 3 {
            e.push(sample_of(s));
        }
    };

    // pola frasa
    for (from, _to, id) in SUBS {
        let n = count_ci(&text, from);
        if n > 0 {
            *counts.entry(*id).or_insert(0) += n;
            if let Some(first) = find_ci(&text, from) {
                let s = &text[first..(first + from.len()).min(text.len())];
                let e = samples.entry(*id).or_default();
                if e.len() < 3 {
                    e.push(sample_of(s));
                }
            }
        }
    }

    // pattern 1: not X but Y
    for s in &all_sents {
        let l = s.to_lowercase();
        let marker = l.contains("not just")
            || l.contains("isn't just")
            || l.contains("is not just")
            || l.contains("bukan sekadar")
            || l.contains("bukan hanya")
            || l.contains("bukan berarti")
            || l.contains("tidak hanya")
            || l.contains("bukannya")
            || l.contains("not merely");
        let second = l.contains(", it's")
            || l.contains(", it is")
            || l.contains("melainkan")
            || l.contains(", tapi")
            || l.contains(", tetapi")
            || l.contains(", namun");
        if marker && second {
            bump(&mut counts, &mut samples, 1, s);
        }
    }

    // pattern 6: triad dipaksa ("a, b, dan c")
    let mut triads = 0usize;
    for s in &all_sents {
        let l = s.to_lowercase();
        let seps = l.matches(", ").count();
        let ands = l.matches(", dan ").count() + l.matches(", and ").count();
        if seps >= 2 && ands >= 1 {
            triads += 1;
        }
    }
    if triads > 0 {
        *counts.entry(6).or_insert(0) += triads;
        samples
            .entry(6)
            .or_default()
            .push(format!("{} kalimat berpola tiga item", triads));
    }

    // pattern 7: pembuka kalimat berulang
    {
        let mut openings: Vec<String> = Vec::new();
        for s in &all_sents {
            let w = words_of(s);
            if let Some(f) = w.first() {
                openings.push(f.clone());
            }
        }
        let mut repeat = 0usize;
        let mut run = 1usize;
        for i in 1..openings.len() {
            if openings[i] == openings[i - 1] {
                run += 1;
                if run >= 2 {
                    repeat += 1;
                }
            } else {
                run = 1;
            }
        }
        if repeat > 0 {
            *counts.entry(7).or_insert(0) += repeat;
            samples
                .entry(7)
                .or_default()
                .push(format!("{} kalimat berurutan dibuka kata yang sama", repeat));
        }
    }

    // pattern 10: hyphen pair berlebihan
    {
        let mut n = 0usize;
        for pair in ["third-party", "well-known", "real-time", "long-term", "high-quality", "client-facing", "data-driven", "decision-making", "end-to-end", "cross-functional"] {
            n += count_ci(&text, pair);
        }
        if n >= 3 {
            *counts.entry(10).or_insert(0) += n;
            samples.entry(10).or_default().push(format!("{} pasangan hyphen", n));
        }
    }

    // pattern 11: fragmen tanpa subjek ("Tidak perlu konfigurasi.")
    {
        let mut n = 0usize;
        for s in &all_sents {
            let l = s.trim().to_lowercase();
            let w = words_of(s).len();
            if w <= 6
                && (l.starts_with("tidak perlu") || l.starts_with("no ") || l.starts_with("tanpa perlu"))
                && (l.ends_with('.') )
            {
                n += 1;
                bump(&mut counts, &mut samples, 11, s);
            }
        }
        if n > 0 {
            *counts.entry(11).or_insert(0) += 0;
        }
    }

    // pattern 14 + 15 + 17: koneksi kabur, -ing dangkal, otoritas pinjaman
    for (list, id) in [
        (VAGUE_LINK, 14u8),
        (SHALLOW_ING, 15u8),
        (BORROWED, 17u8),
        (METAPHOR, 30u8),
    ] {
        for needle in list {
            let n = count_ci(&text, needle);
            if n > 0 {
                *counts.entry(id).or_insert(0) += n;
                if let Some(i) = find_ci(&text, needle) {
                    let e = samples.entry(id).or_default();
                    if e.len() < 3 {
                        let s = &text[i..(i + needle.len()).min(text.len())];
                        e.push(sample_of(s));
                    }
                }
            }
        }
    }
    // metafora paksa: hanya jadi temuan kalau dipakai berulang
    if let Some(c) = counts.get(&30).copied() {
        if c < 3 {
            counts.remove(&30);
        }
    }

    // pattern 31: fragmentasi dramatis (3+ kalimat pendek berturut)
    {
        let mut run = 0usize;
        let mut found = 0usize;
        for s in &all_sents {
            let w = words_of(s).len();
            if w > 0 && w <= 4 && !has_quote(s) {
                run += 1;
                if run >= 3 {
                    found += 1;
                }
            } else {
                run = 0;
            }
        }
        if found > 0 {
            *counts.entry(31).or_insert(0) += found;
            samples
                .entry(31)
                .or_default()
                .push(format!("{} runtunan kalimat pendek (staccato)", found));
        }
    }

    // pattern 32 + 36: pertanyaan retoris
    {
        let mut n = 0usize;
        for s in &all_sents {
            let w = words_of(s).len();
            if s.trim_end().ends_with('?') && w <= 12 && !has_quote(s) {
                n += 1;
                bump(&mut counts, &mut samples, 32, s);
            }
        }
        if n > 0 {
            *counts.entry(36).or_insert(0) += n;
        }
    }

    // pattern 24: heading lalu kalimat pertama mengulang headingnya
    {
        let lines: Vec<&str> = text.split('\n').map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        for i in 1..lines.len() {
            let prev = lines[i - 1].to_lowercase();
            let cur = lines[i].to_lowercase();
            if prev.split_whitespace().count() <= 4 && !prev.ends_with(':') {
                let prev_words: Vec<&str> = prev.split_whitespace().collect();
                if !prev_words.is_empty() && prev_words.iter().all(|w| cur.contains(w)) {
                    *counts.entry(24).or_insert(0) += 1;
                    samples.entry(24).or_default().push(sample_of(lines[i]));
                    break;
                }
            }
        }
    }

    // pattern 2: penutup pendek di akhir paragraf
    for p in &paras {
        let sents = split_sentences(p);
        if sents.len() < 3 {
            continue;
        }
        if let Some(last) = sents.last() {
            let w = words_of(last).len();
            let body = last.trim().to_lowercase();
            if w > 0 && w <= 6 && !has_quote(last) {
                let known = CLOSERS.iter().any(|c| body.starts_with(c));
                if known {
                    *counts.entry(2).or_insert(0) += 1;
                    samples.entry(2).or_default().push(sample_of(last));
                }
            }
        }
    }

    // pattern 37: dialog. Narasi tanpa satu baris dialog pun adalah pola
    // paling gampang dibaca detektor, karena register bahasanya jadi rata.
    let dialogue = {
        let quoted = text.matches('"').count() / 2;
        let dashed = text
            .lines()
            .filter(|l| {
                let t = l.trim_start();
                t.starts_with("- ") || t.starts_with("– ") || t.starts_with("— ")
            })
            .count();
        quoted + dashed
    };
    if dialogue == 0 {
        *counts.entry(37).or_insert(0) += 1;
        samples
            .entry(37)
            .or_default()
            .push("tidak ada satu baris dialog pun di seluruh cerita".to_string());
    }

    // pattern 38: paragraf inventaris, yaitu paragraf yang isinya deretan
    // kalimat berpola sama (kata pertama sama berulang, atau kebanyakan dibuka
    // kata ganti). Satu paragraf seharusnya satu adegan, bukan daftar kejadian.
    {
        let mut bad = 0usize;
        for p in &paras {
            let sents = split_sentences(p);
            if sents.len() < 5 {
                continue;
            }
            let openings: Vec<String> = sents
                .iter()
                .map(|s| words_of(s).first().cloned().unwrap_or_default())
                .collect();
            let mut run = 1usize;
            let mut repeated = false;
            for i in 1..openings.len() {
                if !openings[i].is_empty() && openings[i] == openings[i - 1] {
                    run += 1;
                } else {
                    run = 1;
                }
                if run >= 3 {
                    repeated = true;
                }
            }
            let pronouns = openings
                .iter()
                .filter(|o| matches!(o.as_str(), "dia" | "ia" | "aku" | "saya" | "mereka"))
                .count();
            let same_shape = pronouns * 2 >= sents.len();
            if repeated || same_shape {
                bad += 1;
                samples
                    .entry(38)
                    .or_default()
                    .push(sample_of(&sents[0]));
            }
        }
        if bad > 0 {
            *counts.entry(38).or_insert(0) += bad;
        }
    }

    // pattern 39: kalimat kepanjangan (>28 kata) yang menumpuk
    {
        let long: Vec<&String> = all_sents
            .iter()
            .filter(|s| words_of(s).len() > 28 && !has_quote(s))
            .collect();
        if !long.is_empty() {
            *counts.entry(39).or_insert(0) += long.len();
            for s in long.iter().take(3) {
                samples.entry(39).or_default().push(sample_of(s));
            }
        }
    }

    // pattern 40: paragraf dibuka penanda waktu. Laporan sensus, bukan cerita.
    {
        const TIME_MARK: &[&str] = &[
            "pada tahun",
            "tahun 1",
            "tahun 2",
            "pada bulan",
            "bulan januari",
            "bulan februari",
            "bulan maret",
            "bulan april",
            "bulan mei",
            "bulan juni",
            "bulan juli",
            "bulan agustus",
            "bulan september",
            "bulan oktober",
            "bulan november",
            "bulan desember",
            "musim ",
            "di tahun",
            "di bulan",
        ];
        let mut n = 0usize;
        for p in &paras {
            let sents = split_sentences(p);
            if let Some(first) = sents.first() {
                let low = first.trim().to_lowercase();
                if TIME_MARK.iter().any(|m| low.starts_with(m)) {
                    n += 1;
                    samples.entry(40).or_default().push(sample_of(first));
                }
            }
        }
        if n > 0 {
            *counts.entry(40).or_insert(0) += n;
        }
    }

    // statistik ritme
    let words = words_of(&text);
    let word_count = words.len();
    let sents_n = all_sents.len();
    let lens: Vec<f64> = all_sents
        .iter()
        .map(|s| words_of(s).len() as f64)
        .filter(|n| *n > 0.0)
        .collect();
    let avg = if lens.is_empty() {
        0.0
    } else {
        lens.iter().sum::<f64>() / lens.len() as f64
    };
    let var = if lens.len() > 1 {
        lens.iter().map(|n| (n - avg).powi(2)).sum::<f64>() / (lens.len() as f64 - 1.0)
    } else {
        0.0
    };
    let burstiness = var.sqrt();
    let mut uniq: HashMap<String, usize> = HashMap::new();
    for w in &words {
        if w.chars().all(|c| c.is_alphabetic()) {
            *uniq.entry(w.clone()).or_insert(0) += 1;
        }
    }
    let alpha_total: usize = uniq.values().sum();
    let type_token = if alpha_total == 0 {
        0.0
    } else {
        uniq.len() as f64 / alpha_total as f64
    };

    // pola struktural dihitung sebagai tell, bukan cuma catatan, supaya skornya
    // jujur: teks bersih dari klise tapi ritmenya rata tetap harus skor rendah.
    if sents_n >= 8 && burstiness < 4.5 {
        *counts.entry(41).or_insert(0) += 1;
        samples.entry(41).or_default().push(format!(
            "burstiness {:.1} (rata-rata kalimat {:.1} kata)",
            burstiness, avg
        ));
    }
    if word_count > 200 && type_token < 0.45 {
        *counts.entry(42).or_insert(0) += 1;
        samples
            .entry(42)
            .or_default()
            .push(format!("TTR {:.2}", type_token));
    }

    // skor: makin tinggi makin bersih dari tell AI
    let mut penalty = 0f64;
    let mut tells: Vec<Tell> = Vec::new();
    let mut ids: Vec<u8> = counts.keys().copied().collect();
    ids.sort();
    for id in ids {
        let (name, group, weight, fix) = meta(id);
        let c = counts[&id];
        penalty += weight as f64 * (c as f64).min(4.0);
        tells.push(Tell {
            id,
            name,
            group,
            weight,
            count: c,
            samples: samples.get(&id).cloned().unwrap_or_default(),
            fix,
        });
    }
    tells.sort_by(|a, b| (b.weight * b.count as u32).cmp(&(a.weight * a.count as u32)));

    let mut notes: Vec<String> = Vec::new();
    if counts.contains_key(&37) {
        notes.push("Cerita ini tidak punya satu baris dialog pun. Itu sebab paling umum sebuah CS dibilang 'hasil AI' walau kosakatanya sudah bersih. Rule engine lokal tidak bisa menambah dialog, jadi pakai tombol 'Rewrite pakai model' di tab ini, atau buka satu adegan sendiri lalu biarkan orang di dalamnya bicara dua tiga kalimat pendek.".to_string());
    }
    if counts.contains_key(&41) {
        notes.push(format!(
            "Ritme kalimat terlalu rata (burstiness {:.1} dari rata-rata {:.1} kata per kalimat). Selipkan beberapa kalimat 3-6 kata di antara yang panjang.",
            burstiness, avg
        ));
    }
    if word_count > 0 && word_count < 300 {
        notes.push(format!(
            "Baru {} kata. Standar CS JGRP biasanya minimal 300 kata.",
            word_count
        ));
    }

    let score = (100.0 - penalty).round().clamp(0.0, 100.0) as u32;

    Report {
        score,
        tells,
        words: word_count,
        paragraphs: paras.len(),
        sentences: sents_n,
        avg_sentence_words: (avg * 10.0).round() / 10.0,
        burstiness: (burstiness * 10.0).round() / 10.0,
        type_token: (type_token * 100.0).round() / 100.0,
        notes,
    }
}

/// Pipeline lengkap: laporan awal, rewrite mekanis, laporan akhir.
pub fn humanize(input: &str) -> Humanized {
    let before = analyze(input);
    let (text, edits, _c, _s) = rewrite(input);
    let after = analyze(&text);
    Humanized {
        before,
        text,
        after,
        edits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIRTY: &str = "Tentu, berikut adalah cerita tentang Budi yang penuh liku-liku.\n\nMasa Kecil:\n\nSeiring berjalannya waktu, Budi tumbuh di kota yang keras. Ia merupakan seorang anak yang delved into dunia jalanan — bukan sekadar pencari uang, melainkan pencari arti hidup. At its core, yang paling penting adalah keberanian. Ia belajar menunjukkan bahwa hidup itu keras, menegaskan bahwa takdir membawanya ke Los Santos, dan mencerminkan bahwa kota ini tidak pernah tidur. Let that sink in. Dan itu tidak apa-apa. 🚀";

    #[test]
    fn strips_watermarks_and_headers() {
        let h = humanize(DIRTY);
        assert!(!h.text.contains("Tentu, berikut"));
        assert!(!h.text.contains("Masa Kecil:"));
        assert!(!h.text.contains('🚀'));
        assert!(!h.text.contains("Seiring berjalannya waktu"));
        assert!(!h.text.contains("penuh liku-liku"));
        assert!(!h.text.contains(" — "));
    }

    #[test]
    fn score_improves() {
        let h = humanize(DIRTY);
        assert!(
            h.after.score > h.before.score,
            "before {} after {}",
            h.before.score,
            h.after.score
        );
    }

    #[test]
    fn detects_structural_tells() {
        let r = analyze("Ia bukan sekadar pekerja, melainkan seorang pejuang. Kota ini keras, dingin, dan tak peduli.");
        assert!(r.tells.iter().any(|t| t.id == 1), "pola not-X-but-Y harus ketangkap");
        assert!(r.tells.iter().any(|t| t.id == 6), "triad harus ketangkap");
    }

    #[test]
    fn keeps_dialogue_intact() {
        let src = "Ia menatap jalanan. \"Kabari aku kalau ada kerjaan.\" Ia berjalan pergi.";
        let h = humanize(src);
        assert!(h.text.contains("Kabari aku kalau ada kerjaan."));
    }

    #[test]
    fn normalizes_unicode() {
        let s = norm_unicode("kata\u{2018}nya\u{2019} ini\u{200B} ada\u{2014}nya");
        assert_eq!(s, "kata'nya' ini ada\u{2014}nya");
    }

    #[test]
    fn cleans_dangling_connectors() {
        let h = humanize("Ia adalah pejuang yang mengukir sejarah.");
        assert!(h.text.ends_with("pejuang."), "hasilnya: {}", h.text);
    }

    #[test]
    fn drops_chatbot_wrapper_before_phrase_subs() {
        let h = humanize("Tentu, berikut adalah cerita tentang Budi. Budi tinggal di Idlewood.");
        assert!(!h.text.contains("Tentu"), "hasilnya: {}", h.text);
        assert!(!h.text.contains("berikut"), "hasilnya: {}", h.text);
    }

    #[test]
    fn flags_missing_dialogue_and_flat_rhythm() {
        let no_dialog = "Dia bangun pagi dan pergi ke bengkel untuk membuka pintu geser yang sudah berkarat di tepi jalan itu. Dia menyapu lantai semen sambil menunggu pelanggan pertama datang membawa motor tua bermesin berisik itu. Dia menghitung uang di meja kayu yang penuh bekas oli hitam dan goresan kunci pas besi itu. Dia menutup bengkel saat lampu jalan mulai menyala di ujung gang sempit dan sepi itu. Dia pulang ke kamar sewaan dan tidur di kasur lantai tanpa sprei bersih itu.";
        let r = analyze(no_dialog);
        assert!(
            r.tells.iter().any(|t| t.id == 37),
            "cerita tanpa dialog harus ketangkap, tells: {:?}",
            r.tells.iter().map(|t| t.id).collect::<Vec<u8>>()
        );
        assert!(r.score < 85, "skor struktur jelek harus turun, dapat {}", r.score);
    }

    #[test]
    fn splits_overlong_sentences() {
        let long = "Dia berjalan menyusuri gang sempit itu dengan langkah cepat sambil menghitung uang di kantong jaket lusuhnya, dan kemudian dia berhenti di depan pintu geser bengkel yang berkarat itu untuk membuka gembok yang sudah lama tidak dia buka sejak kejadian itu. ";
        let h = humanize(long);
        assert!(!h.edits.is_empty() || h.after.sentences >= 1);
        let r = analyze(&h.text);
        assert!(r.sentences >= 2, "kalimat panjang harus dipecah, hasil: {}", h.text);
    }
}
