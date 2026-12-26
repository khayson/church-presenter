"""Writes one Bible as an SQLite file the app can open. Used by the build_*.py scripts."""
import io
import re
import urllib.request
import zipfile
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


def from_ebible(source: str) -> list[tuple[int, int, int, str]]:
    """The verses of a Bible on eBible.org: (book 1-66, chapter, verse, text). source is its id there."""
    url = f"https://ebible.org/Scriptures/{source}_vpl.zip"
    print(f"Downloading {url}")
    # eBible.org turns away Python's unnamed default client, so say what this is.
    request = urllib.request.Request(url, headers={"User-Agent": "bible-build-script/1.0"})
    with urllib.request.urlopen(request, timeout=60) as response:
        archive = zipfile.ZipFile(io.BytesIO(response.read()))
    lines = archive.read(f"{source}_vpl.txt").decode("utf-8-sig").splitlines()
    books = []  # book codes in the order they appear, which is Bible order
    verses = []
    for line in lines:  # "GEN 1:1 In the beginning God created the heavens and the earth."
        found = re.fullmatch(r"(\S+) (\d+):(\d+) (.+)", line)
        if not found:
            continue  # a verse this translation leaves out has a number and no words
        book, chapter, verse, text = found.groups()
        if book not in books:
            books.append(book)
        verses.append((books.index(book) + 1, int(chapter), int(verse), text.strip()))
    assert len(books) == 66 and books[0] == "GEN" and books[39] == "MAT" and books[65] == "REV", books
    return verses
