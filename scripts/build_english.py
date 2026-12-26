"""Downloads public-domain English Bibles from eBible.org and builds src-tauri/bibles/*.sqlite (17 MB of downloads).

Only translations that may be given away: NIV, NKJV, NLT, ESV and Good News are under copyright.

Usage: python scripts/build_english.py
"""
import bible_file

BIBLES = [  # eBible.org id, file, name, short name, number of verses (all but YLT leave out or move a few that old copies don't have, such as Matthew 17:21)
    ("engbsb", "bsb.sqlite", "Berean Standard Bible", "BSB", 31086),
    ("engwebp", "web.sqlite", "World English Bible", "WEB", 31098),
    ("eng-asv", "asv.sqlite", "American Standard Version", "ASV", 31086),
    ("engylt", "ylt.sqlite", "Young's Literal Translation", "YLT", 31102),
]

for source, file, name, short, count in BIBLES:
    bible_file.write(file, name, f"English ({short})", "en", "", bible_file.from_ebible(source), count)
