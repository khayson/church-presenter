"""Puts the church's own NIV, an EasyWorship file (niv.ewb), into its Celer as data/bibles/niv.sqlite.

The NIV is under copyright: it stays with the church that has it, and never goes into src-tauri/bibles, the installer or git.
What is in a data folder is not handed out by scripts/build_release.py.

Usage: python scripts/add_niv.py D:/bibles/niv.ewb "release/Celer USB/data/bibles"
"""
import re
import sys
import zlib
from pathlib import Path

import bible_file


def books_in(data: bytes) -> list[str]:
    """The books, each one a piece packed with zlib, in the order of the Bible."""
    found = []
    at = 0
    while (at := data.find(b"\x78", at)) >= 0:
        unpack = zlib.decompressobj()
        try:
            text = unpack.decompress(data[at:])
        except zlib.error:
            text = b""
        if unpack.eof and re.match(rb"\d+:\d+", text):
            found.append(text.decode("cp1252"))
            at = len(data) - len(unpack.unused_data)
        else:
            at += 1  # only a byte that looked like the start of one
    return found


verses = []
for book, text in enumerate(books_in(Path(sys.argv[1]).read_bytes()), 1):
    for chapter, verse, words in re.findall(r"^(\d+):(\d+) (.+?)\r?$", text, re.M):  # "3:16 For God so loved the world..."
        words = re.sub(r" ?-- (Mt|Mk|Lk|Jn) [\d:,-]+$", "", words)  # a reference from the margin, not of the verse
        verses.append((book, int(chapter), int(verse), words.replace("--", "—").strip()))
bible_file.write(Path(sys.argv[2]).resolve() / "niv.sqlite", "New International Version", "English (NIV)", "en", "© Biblica, Inc.", verses, 31086)
