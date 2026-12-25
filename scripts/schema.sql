-- One file per translation. Shared by scripts/bible_file.py and the Rust tests.
-- abbrev: the short name in the Bible chooser; credit: what the licence asks us to show, empty for public domain.
CREATE TABLE meta (name TEXT NOT NULL, abbrev TEXT NOT NULL, lang TEXT NOT NULL, credit TEXT NOT NULL);
CREATE TABLE verses (
    book INTEGER NOT NULL,      -- 1 = Genesis ... 66 = Revelation
    chapter INTEGER NOT NULL,
    verse INTEGER NOT NULL,
    text TEXT NOT NULL,
    PRIMARY KEY (book, chapter, verse)
);
-- Full-text index over verses.text, with ɛ and ɔ as plain letters (see scripts/bible_file.py).
CREATE VIRTUAL TABLE verses_fts USING fts5(text, content='verses', content_rowid='rowid');
