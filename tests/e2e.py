import json, urllib.request, time

BASE = "http://127.0.0.1:8787"

def call(path, payload=None, timeout=300):
    url = BASE + path
    if payload is None:
        req = urllib.request.Request(url)
    else:
        data = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        req = urllib.request.Request(url, data=data, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read().decode("utf-8"))

report = []

# ---------- 1. simpan cerita hasil tes sebelumnya ke arsip ----------
story1 = json.load(open("gen1.json", encoding="utf-8"))["results"][0]
sv = call("/api/save", {"title": story1["title"], "text": story1["story"],
                       "score": story1["after"]["score"], "model": story1["model"]})
report.append(("save", sv.get("ok"), "total arsip %s" % sv.get("total")))
lib = call("/api/library")
report.append(("library", lib.get("ok"), "%d item: %s" % (len(lib["items"]), lib["items"][0]["title"])))

# ---------- 2. generate varian kedua, gaya testimoni ----------
req = json.load(open("genreq.json", encoding="utf-8"))
req["style"] = "testimoni"
req["seed"] = 4242
req["name"] = "Marcus Delgado"
t0 = time.time()
g2 = call("/api/generate", req)
dt = time.time() - t0
if g2.get("ok"):
    r = g2["results"][0]
    report.append(("generate#2", True, "%s | %.0fs | skor %d->%d | tell %d->%d | kata %d | mirip arsip %.1f%%"
                   % (r["model"], dt, r["before"]["score"], r["after"]["score"],
                      r["before"]["tell_total"], r["after"]["tell_total"], r["after"]["words"], r["similarity"])))
    open("gen2.json", "w", encoding="utf-8").write(json.dumps(r, ensure_ascii=False, indent=1))
    # cerita 2 vs cerita 1, dua-duanya karakter sama, gaya beda
    sim = call("/api/similarity", {"text": r["story"], "refs": [story1["story"]]})
    report.append(("similarity 2-vs-1", sim.get("ok"),
                   ", ".join("%s: %.1f%%" % (x["label"], x["similarity"]) for x in sim["rows"])))
else:
    report.append(("generate#2", False, str(g2.get("error"))[:300]))

# ---------- 3. humanize teks slop AI panjang (rule engine lokal) ----------
slop = """Tentu, berikut adalah cerita tentang seorang pemuda. 🚀

Early Life:

Seiring berjalannya waktu, Andi tumbuh di tengah kerasnya kehidupan kota yang tak pernah tidur. Ia merupakan sosok yang penuh liku-liku — bukan sekadar pencari nafkah, melainkan seorang pejuang yang mengukir sejarah. At its core, yang paling penting adalah keberanian. Kota ini adalah saksi bisu perjalanan panjangnya.

Hidupnya bagaikan roda yang berputar, penuh suka duka dan asam garam kehidupan. Banyak orang bilang dia tidak dapat dipungkiri sebagai legenda. Ia dharma. Ia tentu saja, menunjukkan bahwa hidup itu keras, menegaskan bahwa takdir membawanya ke jalan ini, dan mencerminkan bahwa semua ini tidak pernah terpikirkan. Let that sink in. Dan itu tidak apa-apa.

Kesimpulan:

Pada akhirnya, masa depan cerah menantinya di depan mata. Demikianlah kisah Andi, semoga membantu!"""

h = call("/api/humanize", {"text": slop})
if h.get("ok"):
    report.append(("humanize slop", True, "skor %d->%d | tell %d->%d"
                   % (h["before"]["score"], h["after"]["score"], h["before"]["tell_total"], h["after"]["tell_total"])))
    open("hum_slop.txt", "w", encoding="utf-8").write(h["story"])
    report.append(("  edit mekanis", True, ", ".join("%s x%d" % (e["label"], e["count"]) for e in h["edits"])))
    report.append(("  tell sisa", True, ", ".join("#%d %s x%d" % (t["id"], t["name"], t["count"]) for t in h["after"]["tells"]) or "bersih"))

# ---------- 4. scan saja ----------
sc = call("/api/scan", {"text": slop})
report.append(("scan", sc.get("ok"), "tell %d, skor %d" % (sc["report"]["tell_total"], sc["report"]["score"])))

for name, ok, info in report:
    print(("[OK] " if ok else "[FAIL] ") + name.ljust(20) + str(info))

print()
print("=== teks slop setelah humanize ===")
print(open("hum_slop.txt", encoding="utf-8").read())
