"""Downloads the open Asante and Akuapem Twi Bibles from eBible.org and builds src-tauri/bibles/*_twi.sqlite.

Both are © Biblica, Inc. under CC BY-SA 4.0: free to share with the credit below. Don't change the text;
the licence asks changed copies to drop the Biblica name.

Usage: python scripts/build_twi.py
"""
import io
import re
import urllib.request
import zipfile

import bible_file

CREDIT = ("Biblica® Open {} Twi Contemporary Bible™, Copyright © 1996, 2020 by Biblica, Inc. Free to share under "
          "CC BY-SA 4.0 (creativecommons.org/licenses/by-sa/4.0). The original is free at biblica.com and open.bible.")
BIBLES = [  # eBible.org id, file, name, dialect, language code (Rust: names in reference.rs)
    ("twiasante", "asante_twi.sqlite", "Asante Twi Nkwa Asɛm", "Asante", "tw-asante"),
    ("twi", "akuapem_twi.sqlite", "Akuapem Twi Nkwa Asɛm", "Akuapem", "tw-akuapem"),
]

for source, file, name, dialect, lang in BIBLES:
    url = f"https://ebible.org/Scriptures/{source}_vpl.zip"
    print(f"Downloading {url}")
    # eBible.org turns away Python's unnamed default client, so say what this is.
    request = urllib.request.Request(url, headers={"User-Agent": "bible-build-script/1.0"})
    with urllib.request.urlopen(request, timeout=60) as response:
        archive = zipfile.ZipFile(io.BytesIO(response.read()))
    lines = archive.read(f"{source}_vpl.txt").decode("utf-8-sig").splitlines()
    books = []  # book codes in the order they appear, which is Bible order
    verses = []
    for line in lines:  # "GEN 1:1 Ahyɛaseɛ no Onyankopɔn bɔɔ ɔsoro ne asase."
        book, chapter, verse, text = re.fullmatch(r"(\S+) (\d+):(\d+) (.+)", line).groups()
        if book not in books:
            books.append(book)
        verses.append((books.index(book) + 1, int(chapter), int(verse), text.strip()))
    assert books[0] == "GEN" and books[39] == "MAT" and books[65] == "REV", books
    bible_file.write(file, name, f"{dialect} Twi", lang, CREDIT.format(dialect), verses, 31100)
