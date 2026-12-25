"""Downloads the public-domain King James Version and builds src-tauri/bibles/kjv.sqlite.

Usage: python scripts/build_kjv.py
"""
import json
import urllib.request

import bible_file

SOURCE = "https://raw.githubusercontent.com/scrollmapper/bible_databases/master/formats/json/KJV.json"

print(f"Downloading {SOURCE}")
with urllib.request.urlopen(SOURCE, timeout=60) as response:
    books = json.load(response)["books"]
verses = [(b, c["chapter"], v["verse"], v["text"].strip())
          for b, book in enumerate(books, start=1)
          for c in book["chapters"]
          for v in c["verses"]]
bible_file.write("kjv.sqlite", "King James Version", "English (KJV)", "en", "", verses, 31102)
