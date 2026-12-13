import json, re, urllib.request, time

BASE = "http://127.0.0.1:8787"
SRC = r"C:\Users\Djatinegoro\AppData\Local\hermes\composer-pastes\pasted_content_2026-12-12_09-52-17-771_8b4f91.txt"


def call(path, payload, timeout=300):
    d = json.dumps(payload, ensure_ascii=False).encode("utf-8")
    r = urllib.request.Request(BASE + path, data=d, headers={"Content-Type": "application/json"})
    return json.loads(urllib.request.urlopen(r, timeout=timeout).read().decode("utf-8"))


txt = re.sub(r"^```[a-z]*\n", "", open(SRC, encoding="utf-8").read()).strip().strip("`").strip()
open("his_story.txt", "w", encoding="utf-8").write(txt)

print("=== LANGKAH 1: rule engine lokal (tanpa API) ===")
h = call("/api/humanize", {"text": txt})
print("skor %d -> %d | burstiness %.1f -> %.1f | kalimat %d -> %d"
      % (h["before"]["score"], h["after"]["score"], h["before"]["burstiness"], h["after"]["burstiness"],
         h["before"]["sentences"], h["after"]["sentences"]))
print("edit:", ", ".join("%s x%d" % (e["label"], e["count"]) for e in h["edits"]) or "(tidak ada)")
d1 = [x for x in h["after"]["tells"] if x["id"] in (37, 39)]
print("struktur sisa:", ", ".join("#%d %s x%d" % (x["id"], x["name"], x["count"]) for x in d1))
open("his_rule_fixed.txt", "w", encoding="utf-8").write(h["story"])

print()
print("=== LANGKAH 2: rewrite struktural pakai model (yang bisa nambah dialog) ===")
t0 = time.time()
r = call("/api/rewrite", {"text": h["story"], "model": "gemini/gemini-3.8-flash"})
if not r.get("ok"):
    print("GAGAL:", r.get("error"))
else:
    print("model %s | %.0f detik" % (r["model"], time.time() - t0))
    print("skor %d -> %d | burstiness %.1f -> %.1f | dialog: %s"
          % (r["before"]["score"], r["after"]["score"], r["before"]["burstiness"], r["after"]["burstiness"],
             "ADA" if not any(t["id"] == 37 for t in r["after"]["tells"]) else "MASIH KOSONG"))
    print("tell sisa:", ", ".join("#%d %s" % (x["id"], x["name"]) for x in r["after"]["tells"]) or "bersih")
    open("his_model_fixed.txt", "w", encoding="utf-8").write(r["story"])
    print()
    print(r["story"])
