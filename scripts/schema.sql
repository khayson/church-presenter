-- One file per translation. Shared by scripts/build_kjv.py and the Rust tests.
CREATE TABLE meta (name TEXT NOT NULL, abbrev TEXT NOT NULL, lang TEXT NOT NULL);
CREATE TABLE verses (
    book INTEGER NOT NULL,      -- 1 = Genesis ... 66 = Revelation
    chapter INTEGER NOT NULL,
    verse INTEGER NOT NULL,
    text TEXT NOT NULL,
    PRIMARY KEY (book, chapter, verse)
);
-- Full-text index over verses.text; fill it with: INSERT INTO verses_fts(verses_fts) VALUES('rebuild');
CREATE VIRTUAL TABLE verses_fts USING fts5(text, content='verses', content_rowid='rowid');
