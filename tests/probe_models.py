import json, os, sys, time, urllib.request, urllib.error

# Ambil endpoint dan key dari environment variable (atau cs.env tidak dibaca di sini).
# Contoh di PowerShell:
#   $env:CS_ENDPOINT = "http://127.0.0.1:20128/v1"
#   $env:CS_API_KEY  = "isi-token-gateway"
#   python tests/probe_models.py
ENDPOINT = os.environ.get("CS_ENDPOINT", "").rstrip("/")
KEY = os.environ.get("CS_API_KEY", "")
if not ENDPOINT or not KEY:
    sys.exit("CS_ENDPOINT dan CS_API_KEY belum diset di environment variable. Lihat komentar di atas file ini.")
URL = ENDPOINT + "/chat/completions"

CANDIDATES = [
    "a",
    "gemini/gemini-3.8-flash",
    "gemini/gemini-3.7-flash",
    "gemini/gemini-3.6-flash",
    "gemini/gemma-4-31b-it",
    "deepseek-web/deepseek-v4-flash",
    "deepseek-web/deepseek-v4-pro",
    "ag/gemini-4-argon-low",
    "ag/gemini-3.8-flash-low",
    "ag/claude-sonnet-5-5-low",
]


def probe(model):
    body = json.dumps({
        "model": model,
        "messages": [{"role": "user", "content": "Balas satu kata: SIAP"}],
        "max_tokens": 2500,
        "stream": False,
    }).encode()
    req = urllib.request.Request(URL, data=body, headers={
        "Content-Type": "application/json",
        "Authorization": "Bearer " + KEY,
    })
    t0 = time.time()
    try:
        with urllib.request.urlopen(req, timeout=45) as r:
            raw = r.read().decode("utf-8", "replace")
            dt = time.time() - t0
            try:
                d = json.loads(raw)
                txt = (d.get("choices", [{}])[0].get("message", {}).get("content") or "").strip()
                if txt:
                    return True, "%.1fs  isi: %s" % (dt, txt[:40])
                fr = d.get("choices", [{}])[0].get("finish_reason")
                return False, "%.1fs  200 tapi isi kosong (finish=%s), naikkan max_tokens" % (dt, fr)
            except Exception:
                return False, "%.1fs  200 tapi body bukan JSON: %s" % (dt, raw[:80])
    except urllib.error.HTTPError as e:
        raw = e.read().decode("utf-8", "replace")
        msg = raw.replace("\n", " ")
        try:
            d = json.loads(raw)
            msg = d.get("error", {}).get("message", raw)
        except Exception:
            pass
        code = ""
        for token in ["429", "FreeUsageLimitError", "403", "502", "503", "404", "401"]:
            if token in msg:
                code = token
                break
        return False, "HTTP %d %s  %s" % (e.code, code, msg[:100])
    except Exception as e:
        return False, "error: %s" % str(e)[:80]


ok = []
for m in CANDIDATES:
    good, info = probe(m)
    print(("OK   " if good else "GAGAL") + "  " + m.ljust(34) + info)
    if good:
        ok.append(m)
    time.sleep(2)

print()
print("model yang jalan sekarang:", ", ".join(ok) if ok else "tidak ada")