"""Writes one Bible as an SQLite file the app can open. Used by the build_*.py scripts."""
import os
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The index holds plain letters, so typing "onyankopon" finds "Onyankopɔn". plain_letters() in reference.rs does the same.
PLAIN = str.maketrans({"ɛ": "e", "Ɛ": "e", "ɔ": "o", "Ɔ": "o", "ʼ": "'", "’": "'"})


def write(file, name, abbrev, lang, credit, verses, expected):
    """verses: (book 1-66, chapter, verse, text). expected: how many there must be; catches a cut-off or changed download."""
    out = ROOT / "src-tauri" / "bibles" / file
    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_suffix(".tmp")
    tmp.unlink(missing_ok=True)
    db = sqlite3.connect(tmp)
    db.executescript((ROOT / "scripts" / "schema.sql").read_text(encoding="utf-8"))
    db.execute("INSERT INTO meta VALUES (?, ?, ?, ?)", (name, abbrev, lang, credit))
    db.executemany("INSERT INTO verses VALUES (?, ?, ?, ?)", verses)
    rows = db.execute("SELECT rowid, text FROM verses").fetchall()
    db.executemany("INSERT INTO verses_fts(rowid, text) VALUES (?, ?)", ((i, text.translate(PLAIN)) for i, text in rows))
    books = db.execute("SELECT count(DISTINCT book) FROM verses").fetchone()[0]
    assert books == 66, f"expected 66 books, got {books}"
    assert len(rows) == expected, f"expected {expected} verses, got {len(rows)}"
    db.commit()
    db.execute("VACUUM")
    db.close()
    os.replace(tmp, out)  # only replace a good existing file once the new one is complete
    print(f"Wrote {out} ({len(rows)} verses)")
