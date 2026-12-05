"""Downloads the public-domain King James Version and builds src-tauri/bibles/kjv.sqlite.

Usage: python scripts/build_kjv.py
"""
import json
import os
import sqlite3
import urllib.request
from pathlib import Path

SOURCE = "https://raw.githubusercontent.com/scrollmapper/bible_databases/master/formats/json/KJV.json"
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "src-tauri" / "bibles" / "kjv.sqlite"
EXPECTED_VERSES = 31102  # every KJV verse; catches a truncated or changed download

print(f"Downloading {SOURCE}")
with urllib.request.urlopen(SOURCE, timeout=60) as response:
    books = json.load(response)["books"]
assert len(books) == 66, f"expected 66 books, got {len(books)}"

OUT.parent.mkdir(parents=True, exist_ok=True)
tmp = OUT.with_suffix(".tmp")
tmp.unlink(missing_ok=True)
db = sqlite3.connect(tmp)
db.executescript((ROOT / "scripts" / "schema.sql").read_text(encoding="utf-8"))
db.execute("INSERT INTO meta VALUES ('King James Version', 'KJV', 'en')")
db.executemany(
    "INSERT INTO verses VALUES (?, ?, ?, ?)",
    ((b, c["chapter"], v["verse"], v["text"].strip())
     for b, book in enumerate(books, start=1)
     for c in book["chapters"]
     for v in c["verses"]),
)
db.execute("INSERT INTO verses_fts(verses_fts) VALUES('rebuild')")
count = db.execute("SELECT count(*) FROM verses").fetchone()[0]
assert count == EXPECTED_VERSES, f"expected {EXPECTED_VERSES} verses, got {count}"
db.commit()
db.execute("VACUUM")
db.close()
os.replace(tmp, OUT)  # only replace a good existing file once the new one is complete
print(f"Wrote {OUT} ({count} verses)")
