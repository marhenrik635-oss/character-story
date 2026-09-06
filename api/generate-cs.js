export const config = {
  maxDuration: 60,
};

// 1. Unicode & Watermark Cleanser (Layer A - based on guillaumemeyer/watermarks-remover)
function cleanWatermarksAndUnicode(text) {
  if (!text) return '';

  // Potong jika model menghasilkan catatan dev "skipped:" atau "add when:"
  let cleaned = text.split(/\n(?:\s*[-*•]\s*)?(?:skipped|add when|catatan):/i)[0];

  // Hapus invisible code points & zero-width tokens steganography (Anthropic/OpenAI/Gemini watermark tokens)
  const stripRegex = /[\u00AD\u034F\u061C\u115F\u1160\u17B4\u17B5\u180B-\u180F\u200B-\u200F\u202A-\u202E\u2060-\u206F\uFEFF\uFE00-\uFE0F\u3164\uFFA0\uFFF9-\uFFFB]/g;
  cleaned = cleaned.replace(stripRegex, '');

  // Normalisasi spasi homoglyph exotic jadi space ASCII biasa (0x0020)
  const spaceHomoglyphs = /[\u00A0\u1680\u2000-\u200A\u202F\u205F\u3000]/g;
  cleaned = cleaned.replace(spaceHomoglyphs, ' ');

  // Normalisasi quote/kutip miring AI jadi quote lurus
  cleaned = cleaned.replace(/[\u2018\u2019]/g, "'").replace(/[\u201C\u201D]/g, '"');

  // Ganti em-dash / en-dash (tanda AI khas) menjadi koma atau tanda sambung biasa
  cleaned = cleaned.replace(/\s*[\u2014\u2013]\s*/g, ', ').replace(/(\s*)--(\s*)/g, ', ');

  // Hapus bullet point / formatting sisa markdown kalau ada
  cleaned = cleaned.replace(/^[\s*#-]+(?=[A-Za-z0-9])/gm, '');

  // Bersihkan sisa section header khas AI (Masa Kecil:, Background:, Profil:, etc.)
  cleaned = cleaned.replace(/^(Masa Kecil|Early Life|Background|Profil|Nama|Umur|Tujuan|Ending|Bab \d+|Chapter \d+):[\s]*/gmi, '');

  // Layer B: Deteksi & eliminasi frasa klise AI yang sering memicu detektor AI & plagiarisme
  const aiClichés = [
    [/\bseiring berjalannya waktu\b/gi, 'perlahan demi perlahan'],
    [/\bmenjadi saksi bisu\b/gi, 'melihat langsung'],
    [/\blembaran baru\b/gi, 'awal baru'],
    [/\btak terbayangkan\b/gi, 'sulit dipercaya'],
    [/\btidak pernah terpikirkan\b/gi, 'tak pernah disangka'],
    [/\bmerupakan sebuah bukti\b/gi, 'menjadi bukti'],
    [/\btapestry\b/gi, 'complex reality'],
    [/\btestament\b/gi, 'proof'],
    [/\bdelve into\b/gi, 'explore'],
    [/\bin order to\b/gi, 'to'],
    [/\bdue to the fact that\b/gi, 'because']
  ];
  for (const [pattern, replacement] of aiClichés) {
    cleaned = cleaned.replace(pattern, replacement);
  }

  // Rapikan tanda baca & spasi
  cleaned = cleaned.replace(/,\s*,/g, ',');
  cleaned = cleaned.replace(/\s*,\s*([.!?])/g, '$1');
  cleaned = cleaned.replace(/[ \t]+/g, ' ');
  cleaned = cleaned.replace(/\n\s*\n\s*\n+/g, '\n\n');

  return cleaned.trim();
}

function buildSystemPrompt(language, vibe) {
  const isIndo = language === 'indonesian';
  const isItalian = language === 'italian';

  if (isIndo) {
    return `Kamu adalah seorang penulis cerita fiksi profesional (ghostwriter). Tugasmu adalah menuliskan riwayat hidup (Character Story) untuk karakter GTA SAMP Roleplay dalam BAHASA INDONESIA PENUH.

ATURAN WAJIB & ANTI-DETEKSI AI:
1. BAHASA: Wajib 100% BAHASA INDONESIA yang natural, mengalir, dan realistis. JANGAN ADA SATU KALIMAT PUN BAHASA INGGRIS.
2. FORMAT PROSA MURNI: Cerita harus berupa 3 sampai 4 paragraf narasi bersambung tanpa judul, tanpa sub-judul (JANGAN gunakan 'Masa Kecil:', 'Latar Belakang:', 'Tahun...', dsb), dan tanpa penomoran.
3. ALUR KRONOLOGIS: Mulai dari kelahiran dan masa kecil, perjuangan hidup/titik balik, hingga alasan merantau dan nasibnya di Los Santos sesuai instruksi.
4. GAYA TULISAN MANUSIA:
   - Variasikan panjang kalimat secara dinamis (campur kalimat pendek tegas dengan kalimat mengalir).
   - Gunakan detail sensorik realistis dan membumi (bau aspal, suara mesin tua, asap rokok, dinginnya lantai, utang, realitas jalanan) bukan kalimat puitis klise.
   - HINDARI KATA KLISE AI: Jangan gunakan kata 'seiring berjalannya waktu', 'menjadi saksi bisu', 'tak terbayangkan', 'lembaran baru', 'tapestry', 'testament', 'delve', 'takdir'.
5. PANJANG KATA: Wajib menulis minimal 350 - 500 kata.
6. OUTPUT BERSIH: Langsung mulai kalimat pertama cerita. Jangan berikan kalimat pembuka/salam (seperti 'Tentu, ini ceritanya') dan jangan berikan kalimat penutup.`;
  }

  if (isItalian) {
    return `Sei uno scrittore di narrativa professionista. Il tuo compito è scrivere la storia biografica di un personaggio per GTA SAMP Roleplay in LINGUA ITALIANA.

REGOLE CRITICHE:
1. LINGUA: Scrivi l'INTERA storia in italiano naturale e fluido.
2. Niente titoli, niente sottotitoli (NO "Infanzia:", NO "Background:"), niente elenchi. Solo 3-4 paragrafi continui.
3. Dettagli realistici, crudi e umani. Evita cliché AI.
4. Lunghezza: 350-500 parole.`;
  }

  return `You are a professional fiction ghostwriter. Your job is to write a compelling character life story for GTA SAMP Roleplay in NATURAL ENGLISH.

MANDATORY RULES:
1. LANGUAGE: Write the ENTIRE story in natural, grounded English.
2. PURE PROSE ONLY: Strictly 3-4 unbroken paragraphs. ZERO headers/subtitles (NO "Early Life:", NO "Background:"), no bullet points, no metadata.
3. HUMANIZED STYLE:
   - Dynamic sentence lengths. Mix short punchy lines with flowing observations.
   - Grounded street-level sensory details (exhaust fumes, cold concrete, diner coffee, unpaid bills).
   - NO AI CLICHES: Never use "tapestry", "testament", "delve", "beacon of hope", "little did he know", "in a world where".
4. WORD COUNT: Exactly 350 - 500 words.
5. CLEAN OUTPUT: Output pure narrative text directly. No intro greeting, no outro commentary.`;
}

export default async function handler(req, res) {
  if (req.method !== 'POST') {
    return res.status(405).json({ success: false, error: 'Method Not Allowed' });
  }

  try {
    const {
      prompt,
      icName,
      age,
      dob,
      pob,
      language: rawLang,
      vibe: rawVibe,
      job,
      plot,
      ending
    } = req.body || {};

    // Fallback parsing if legacy string prompt was sent
    const g = (pattern) => {
      if (!prompt || typeof prompt !== 'string') return '';
      const m = prompt.match(pattern);
      return m ? m[1].trim() : '';
    };

    const finalName = icName || g(/Name:\s*([^\n]+)/i) || g(/Character Name[\s\S]{0,30}?:\s*([^\n]+)/i) || 'Lorenzo';
    const finalAge = age || g(/Age:\s*([^\n]+)/i) || '25';
    const finalDob = dob || g(/Date of birth:\s*([^\n]+)/i) || '';
    const finalPob = pob || g(/Place of birth:\s*([^\n]+)/i) || '';
    const langInput = (rawLang || g(/in\s+(\w+)\s+language/i) || g(/Story Language[\s\S]{0,30}?:\s*(\w+)/i) || 'indonesian').toLowerCase();
    const language = langInput.includes('indo') ? 'indonesian' : langInput.includes('ital') ? 'italian' : 'english';
    const vibeInput = (rawVibe || g(/Vibe \/ Alignment:\s*([^\n]+)/i) || 'good').toLowerCase();
    const vibe = (vibeInput.includes('good') || vibeInput.includes('honest') || vibeInput.includes('baik')) ? 'good' : 'bad';
    const finalJob = job || g(/Target Job:\s*([^\n]+)/i) || g(/Profession:\s*([^\n]+)/i) || '';
    const finalPlot = plot || g(/Main plot elements to follow:\n([\s\S]*?)(?=\nEnding details:|$)/i) || '';
    const finalEnding = ending || g(/Ending details:\n([\s\S]*?)(?=\nCRITICAL|$)/i) || '';

    const aiEndpoint = process.env.AI_ENDPOINT || 'http://203.83.46.48:44645/v1/chat/completions';
    const aiApiKey = process.env.NINEROUTER_API_KEY || process.env.ROUTER_API_KEY || process.env.AI_API_KEY || 'sk-dccd02cc8ccf53e8-zqx07k-0f0bc410';
    const aiModel = process.env.AI_MODEL || 'abcd';

    const sysP = buildSystemPrompt(language, vibe);

    let usrP = '';
    if (language === 'indonesian') {
      usrP = `Tulis riwayat hidup (Character Story) untuk karakter GTA SAMP berikut:
- Nama Karakter: ${finalName}
- Usia: ${finalAge} tahun
- Tempat & Tanggal Lahir: ${finalPob || 'Tidak disebutkan'}, ${finalDob || 'Tidak disebutkan'}
- Karakter & Arah Hidup: ${vibe === 'good' ? 'Warga sipil jujur, taat hukum, pekerja keras berjuang dari bawah' : 'Keras, terlibat pergaulan jalanan/kriminal, dingin dan oportunis'}
- Pekerjaan / Cita-cita: ${finalJob || 'Pekerja di Los Santos'}

Latar Belakang / Alur Utama:
${finalPlot || 'Lahir di keluarga sederhana, menghadapi kerasnya lingkungan sejak kecil, lalu memutuskan pindah ke Los Santos untuk mencari kehidupan baru.'}

Ending Cerita:
${finalEnding || 'Berhasil menetap di Los Santos dan menjalani profesinya dengan tekad penuh.'}

Instruksi: Tulis 350-500 kata dalam 3-4 paragraf narasi bersambung bahasa Indonesia. Jangan gunakan format data sheet atau judul bab.`;
    } else {
      usrP = `Write a character life story for GTA SAMP:
- Character Name: ${finalName}
- Age: ${finalAge}
- Birth Details: ${finalPob}, ${finalDob}
- Alignment: ${vibe === 'good' ? 'Honest citizen trying to make a clean living' : 'Street smart, gritty, criminal ties'}
- Target Profession: ${finalJob}

Core Plot:
${finalPlot}

Ending Details:
${finalEnding}

Requirement: 350-500 words in 3-4 unbroken paragraphs in ${language}. No sub-headers or bullet points.`;
    }

    const headers = { 'Content-Type': 'application/json' };
    if (aiApiKey) {
      headers['Authorization'] = `Bearer ${aiApiKey}`;
    }

    const aiRes = await fetch(aiEndpoint, {
      method: 'POST',
      headers,
      body: JSON.stringify({
        model: aiModel,
        messages: [
          { role: 'system', content: sysP },
          { role: 'user', content: usrP }
        ],
        temperature: 0.95,
        top_p: 0.95,
        max_tokens: 4096,
        presence_penalty: 0.4,
        frequency_penalty: 0.3,
        stream: false
      })
    });

    if (!aiRes.ok) {
      const errText = await aiRes.text();
      throw new Error(`AI API error (${aiRes.status}): ${errText}`);
    }

    const data = await aiRes.json();
    const rawContent = data?.choices?.[0]?.message?.content || data?.choices?.[0]?.message?.reasoning_content || '';
    if (!rawContent || rawContent.trim().length < 50) {
      throw new Error('AI generated insufficient content.');
    }

    // Post-processing: Bersihkan AI Watermark, Invisible Unicode, & Sisa Header
    const story = cleanWatermarksAndUnicode(rawContent);
    const wordCount = story.split(/\s+/).filter(w => w.length > 0).length;

    return res.status(200).json({ success: true, story, wordCount });
  } catch (err) {
    return res.status(500).json({ success: false, error: err.message });
  }
}
