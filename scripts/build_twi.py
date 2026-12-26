"""Downloads the open Asante and Akuapem Twi Bibles from eBible.org and builds src-tauri/bibles/*_twi.sqlite.

Both are © Biblica, Inc. under CC BY-SA 4.0: free to share with the credit below. Don't change the text;
the licence asks changed copies to drop the Biblica name.

Usage: python scripts/build_twi.py
"""
import bible_file

CREDIT = ("Biblica® Open {} Twi Contemporary Bible™, Copyright © 1996, 2020 by Biblica, Inc. Free to share under "
          "CC BY-SA 4.0 (creativecommons.org/licenses/by-sa/4.0). The original is free at biblica.com and open.bible.")
BIBLES = [  # eBible.org id, file, name, dialect, language code (Rust: names in reference.rs)
    ("twiasante", "asante_twi.sqlite", "Asante Twi Nkwa Asɛm", "Asante", "tw-asante"),
    ("twi", "akuapem_twi.sqlite", "Akuapem Twi Nkwa Asɛm", "Akuapem", "tw-akuapem"),
]

for source, file, name, dialect, lang in BIBLES:
    verses = bible_file.from_ebible(source)
    bible_file.write(file, name, f"{dialect} Twi", lang, CREDIT.format(dialect), verses, 31100)
