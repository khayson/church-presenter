//! One Bible translation stored in its own SQLite file (schema: scripts/schema.sql).

use crate::reference::{distance, names, plain_letters, Reference, LANGUAGES};
use rusqlite::{Connection, OpenFlags, Row};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Verse {
    #[serde(default)] // schedules saved before there were several Bibles don't have it
    pub bible: String, // the Bible's id, so a live passage carries on in the same one
    pub book: u8, // 1 = Genesis ... 66 = Revelation
    pub book_name: String, // in the Bible's own language
    pub chapter: u32,
    pub verse: u32,
    pub text: String,
    #[serde(default)]
    pub also: Option<Also>, // the same verse in a second language, shown under it
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Also {
    pub bible: String,
    pub book_name: String,
    pub text: String,
}

/// Puts the same verses from a second Bible with these. A verse it doesn't have stays alone.
pub fn add_second(verses: &mut [Verse], second: &Bible) -> rusqlite::Result<()> {
    for v in verses.iter_mut().filter(|v| v.bible != second.id) {
        let same = Reference { book: v.book, chapter: v.chapter, verse: Some(v.verse), end: None };
        v.also = second.passage(&same)?.pop().map(|s| Also { bible: s.bible, book_name: s.book_name, text: s.text });
    }
    Ok(())
}

pub struct Bible {
    conn: Connection,
    pub id: String,      // the file name without its ending, e.g. "kjv"
    pub name: String,    // full name, shown under a verse
    pub title: String,   // short name for the chooser
    pub credit: String,  // what the licence asks us to show; empty for public domain
    pub language: usize, // which of names() is this Bible's language
}

const COLUMNS: &str = "v.book, v.chapter, v.verse, v.text";

impl Bible {
    pub fn open(path: &Path) -> rusqlite::Result<Bible> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let id = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        Bible::new(conn, id)
    }

    fn new(conn: Connection, id: String) -> rusqlite::Result<Bible> {
        let (name, title, lang, credit): (String, String, String, String) =
            conn.query_row("SELECT name, abbrev, lang, credit FROM meta", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        let language = LANGUAGES.iter().position(|l| *l == lang).unwrap_or(0); // unknown language: English names
        Ok(Bible { conn, id, name, title, credit, language })
    }

    fn to_verse(&self, row: &Row) -> rusqlite::Result<Verse> {
        let book: u8 = row.get(0)?;
        Ok(Verse {
            bible: self.id.clone(),
            book,
            book_name: names(book)[self.language].to_string(),
            chapter: row.get(1)?,
            verse: row.get(2)?,
            text: row.get(3)?,
            also: None,
        })
    }

    /// The books this translation has, in order: number and number of chapters.
    pub fn books(&self) -> rusqlite::Result<Vec<(u8, u32)>> {
        let mut stmt = self.conn.prepare("SELECT book, MAX(chapter) FROM verses GROUP BY book ORDER BY book")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect()
    }

    /// A single verse, a range (possibly across chapters), or a whole chapter.
    pub fn passage(&self, r: &Reference) -> rusqlite::Result<Vec<Verse>> {
        let start = (r.chapter, r.verse.unwrap_or(0));
        let end = r.end.unwrap_or((r.chapter, r.verse.unwrap_or(u32::MAX)));
        // (a, b) >= (c, d) compares chapter first, then verse: SQLite "row values".
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM verses v
             WHERE v.book = ?1 AND (v.chapter, v.verse) >= (?2, ?3) AND (v.chapter, v.verse) <= (?4, ?5)
             ORDER BY v.chapter, v.verse"
        ))?;
        // query_map runs the query and converts each row; collect stops at the first error.
        let rows = stmt.query_map((r.book, start.0, start.1, end.0, end.1), |row| self.to_verse(row))?;
        rows.collect()
    }

    /// The verse after (or before) `v` in Bible order, crossing chapters and books. None at either end.
    pub fn adjacent(&self, v: &Verse, forward: bool) -> rusqlite::Result<Option<Verse>> {
        let (cmp, order) = if forward { (">", "ASC") } else { ("<", "DESC") };
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM verses v WHERE (v.book, v.chapter, v.verse) {cmp} (?1, ?2, ?3)
             ORDER BY v.book {order}, v.chapter {order}, v.verse {order} LIMIT 1"
        ))?;
        // .next() takes the first row if there is one; transpose turns Option<Result> into Result<Option>.
        stmt.query_map((v.book, v.chapter, v.verse), |row| self.to_verse(row))?.next().transpose()
    }

    /// Full-text search, best matches first. Every word must appear in the verse; the last may be half typed.
    /// Special letters are optional: "onyankopon" finds "Onyankopɔn".
    /// near: the book that is open, whose verses come first among equals; 0 for none.
    pub fn search(&self, query: &str, limit: u32, near: u8) -> rusqlite::Result<Vec<Verse>> {
        // Quote each word so FTS5 syntax characters typed by the operator can't break the query.
        let fts_query: Vec<String> = plain_letters(query).split_whitespace()
            .map(|w| format!("\"{}\"", w.replace('"', "\"\"")))
            .collect();
        if fts_query.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM verses_fts JOIN verses v ON v.rowid = verses_fts.rowid
             WHERE verses_fts MATCH ?1 ORDER BY (v.book = ?3) DESC, rank LIMIT ?2"
        ))?;
        let rows = stmt.query_map((fts_query.join(" ") + "*", limit, near), |row| self.to_verse(row))?;
        let mut found = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        // The words in this order first. Sorting keeps the best matches in front among equals.
        let asked = words(query);
        found.sort_by_key(|v| std::cmp::Reverse(longest_run(&asked, &words(&v.text)).len()));
        Ok(found)
    }

    /// When search finds nothing: the verses with most of the words, also when some are misspelt or half remembered.
    pub fn search_closest(&self, query: &str, limit: usize, near: u8) -> rusqlite::Result<Vec<Verse>> {
        // Every word of this Bible, from its own index. The table is only a view on it, and temp because the file is read-only.
        self.conn.execute("CREATE VIRTUAL TABLE IF NOT EXISTS temp.vocabulary USING fts5vocab(main, verses_fts, row)", [])?;
        let known = self.conn.prepare("SELECT term FROM temp.vocabulary")?
            .query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let asked: Vec<String> = words(query).into_iter().filter(|w| w.chars().count() > 2).collect();
        // For each word: the word itself, or the ones that are spelt nearly the same.
        let mut meant: Vec<Vec<String>> = Vec::new();
        for word in &asked {
            if known.iter().any(|k| k.starts_with(word.as_str())) {
                meant.push(vec![word.clone()]);
                continue;
            }
            let allowed = if word.chars().count() < 6 { 1 } else { 2 };
            let near: Vec<(usize, &String)> = known.iter().map(|k| (distance(word, k), k)).filter(|(d, _)| *d <= allowed).collect();
            // Of the nearest, those that begin most like it: "shepard" is "shepherd" rather than "sheared".
            let same_start = |k: &str| k.chars().zip(word.chars()).take_while(|(a, b)| a == b).count();
            if let Some(best) = near.iter().map(|(d, k)| (*d, std::cmp::Reverse(same_start(k)))).min() {
                meant.push(near.iter().filter(|(d, k)| (*d, std::cmp::Reverse(same_start(k))) == best).map(|(_, k)| k.to_string()).collect());
            }
        }
        if meant.is_empty() || meant.len() * 2 < asked.len() {
            return Ok(Vec::new());
        }
        let any: Vec<String> = meant.iter().flatten().map(|w| format!("\"{w}\"*")).collect();
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM verses_fts JOIN verses v ON v.rowid = verses_fts.rowid
             WHERE verses_fts MATCH ?1 ORDER BY rank LIMIT 400"
        ))?;
        let found = stmt.query_map([any.join(" OR ")], |row| self.to_verse(row))?.collect::<rusqlite::Result<Vec<_>>>()?;
        // How many of the asked words each verse has; verses with fewer than the best are not worth reading.
        let count = |v: &Verse| {
            let text = words(&v.text);
            meant.iter().filter(|ways| ways.iter().any(|w| text.iter().any(|t| t.starts_with(w.as_str())))).count()
        };
        let mut counted: Vec<(usize, usize, Verse)> = found.into_iter().map(|v| (count(&v), longest_run(&asked, &words(&v.text)).len(), v)).collect();
        let best = counted.iter().map(|(n, _, _)| *n).max().unwrap_or(0);
        if best * 2 < asked.len() {
            return Ok(Vec::new());
        }
        counted.retain(|(n, _, _)| *n == best);
        counted.sort_by_key(|(_, run, v)| std::cmp::Reverse((*run, v.book == near)));
        Ok(counted.into_iter().map(|(_, _, v)| v).take(limit).collect())
    }

    /// The verse somebody is quoting, and how many words in a row are the same: at least six.
    pub fn quoted(&self, text: &str) -> rusqlite::Result<Option<(Verse, usize)>> {
        let said = words(text);
        // Short words are in almost every verse, so they only slow the search down.
        let mut telling: Vec<String> = said.iter().filter(|w| w.len() > 3).map(|w| format!("\"{w}\"")).collect();
        telling.sort();
        telling.dedup();
        if telling.len() < 2 {
            return Ok(None);
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM verses_fts JOIN verses v ON v.rowid = verses_fts.rowid
             WHERE verses_fts MATCH ?1 ORDER BY rank LIMIT 40"
        ))?;
        let found = stmt.query_map([telling.join(" OR ")], |row| self.to_verse(row))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let runs: Vec<usize> = found.iter().map(|v| longest_run(&said, &words(&v.text)).len()).collect();
        let best = runs.iter().copied().max().unwrap_or(0);
        // A run that many verses share is a stock phrase ("and it came to pass in those days"), not a quotation.
        if best < 6 || runs.iter().filter(|r| **r == best).count() > 3 {
            return Ok(None);
        }
        Ok(found.into_iter().zip(runs).find(|(_, run)| *run == best))
    }
}

/// The verse that is being read aloud from the chapter that is open, and how many words in a row are the same. `now` is the verse
/// read last. Only one chapter is looked at, so fewer words are enough than in `quoted`, and half misheard reading is still followed.
/// All English Bibles are tried: the preacher may read from another one than the church sees.
pub fn read_along(bibles: &[Bible], text: &str, (book, chapter, now): (u8, u32, u32)) -> rusqlite::Result<Option<(u32, usize)>> {
    let said = words(text);
    let mut found = Vec::new();
    for bible in bibles.iter().filter(|b| b.language == 0) {
        for v in bible.passage(&Reference { book, chapter, verse: None, end: None })? {
            let theirs = words(&v.text);
            let run = longest_run(&said, &theirs);
            let has = |letters: usize| run.iter().any(|w| w.len() >= letters);
            // "and he said to them" is in almost every chapter, so one of the words must be a telling one.
            if run.len() >= 5 && has(5) || run.len() == 4 && has(7) {
                found.push((v.verse, run.len()));
            }
        }
    }
    // The same words are often in several verses of a chapter. People read forwards, so then it is the nearest one ahead.
    Ok(found.into_iter().min_by_key(|(verse, run)| (std::cmp::Reverse(*run), *verse < now, verse.abs_diff(now))))
}

fn words(text: &str) -> Vec<String> {
    plain_letters(text).to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// The most words in a row that both have. 'a: what comes back is a piece of `a`.
fn longest_run<'a>(a: &'a [String], b: &[String]) -> &'a [String] {
    let mut best: &[String] = &[];
    let mut before = vec![0; b.len() + 1]; // before[j + 1] = length of the run that ends at the previous word of a and b[j]
    for (i, x) in a.iter().enumerate() {
        let mut now = vec![0; b.len() + 1];
        for (j, y) in b.iter().enumerate() {
            if x == y {
                now[j + 1] = before[j] + 1;
                if now[j + 1] > best.len() {
                    best = &a[i + 1 - now[j + 1]..=i];
                }
            }
        }
        before = now;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::parse;

    fn test_bible() -> Bible {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../scripts/schema.sql")).unwrap();
        conn.execute_batch(
            "INSERT INTO meta VALUES ('King James Version', 'English (KJV)', 'en', '');
             INSERT INTO verses VALUES
               (43, 3, 15, 'That whosoever believeth in him should not perish.'),
               (43, 3, 16, 'For God so loved the world, that he gave his only begotten Son.'),
               (43, 3, 17, 'For God sent not his Son into the world to condemn the world.'),
               (43, 3, 18, 'He that believeth on him is not condemned.'),
               (43, 4, 1, 'When therefore the Lord knew how the Pharisees had heard.'),
               (43, 4, 2, 'Though Jesus himself baptized not, but his disciples.'),
               (46, 13, 1, 'Though I speak with the tongues of men and of angels.');
             INSERT INTO verses_fts(verses_fts) VALUES('rebuild');",
        ).unwrap();
        Bible::new(conn, "kjv".to_string()).unwrap()
    }

    fn refs(verses: &[Verse]) -> Vec<String> {
        verses.iter().map(|v| format!("{} {}:{}", v.book_name, v.chapter, v.verse)).collect()
    }

    #[test]
    fn a_second_language_goes_with_the_verse() {
        let english = test_bible();
        let mut verses = english.passage(&Reference { book: 43, chapter: 3, verse: Some(16), end: Some((3, 17)) }).unwrap();
        assert!(!verses.is_empty());
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../scripts/schema.sql")).unwrap();
        conn.execute("INSERT INTO meta (name, abbrev, lang, credit) VALUES ('T', 'Twi', 'twi', '')", []).unwrap();
        conn.execute("INSERT INTO verses (book, chapter, verse, text) VALUES (43, 3, 16, 'Na sɛnea')", []).unwrap();
        let twi = Bible::new(conn, "twi".into()).unwrap();
        add_second(&mut verses, &twi).unwrap();
        assert_eq!(verses[0].also.as_ref().unwrap().text, "Na sɛnea");
        assert!(verses.iter().skip(1).all(|v| v.also.is_none()), "a verse the second Bible doesn't have stays alone");
        add_second(&mut verses, &english).unwrap();
        assert_eq!(verses[0].also.as_ref().unwrap().bible, "twi", "a Bible is never put with itself");
    }

    #[test]
    fn looks_up_verse_range_and_chapter() {
        let b = test_bible();
        assert_eq!(refs(&b.passage(&parse("John 3:16").unwrap()[0]).unwrap()), ["John 3:16"]);
        assert_eq!(refs(&b.passage(&parse("Jn 3:16-18").unwrap()[0]).unwrap()), ["John 3:16", "John 3:17", "John 3:18"]);
        assert_eq!(b.passage(&parse("John 3").unwrap()[0]).unwrap().len(), 4);
        assert_eq!(refs(&b.passage(&parse("1 Cor 13").unwrap()[0]).unwrap()), ["1 Corinthians 13:1"]);
        assert!(b.passage(&parse("John 9:99").unwrap()[0]).unwrap().is_empty());
        assert_eq!(refs(&b.passage(&parse("John 3:18-4:2").unwrap()[0]).unwrap()), ["John 3:18", "John 4:1", "John 4:2"]);
    }

    #[test]
    fn lists_only_the_books_it_has() {
        assert_eq!(test_bible().books().unwrap(), [(43, 4), (46, 13)]);
    }

    #[test]
    fn half_remembered_and_misspelt_words_are_found() {
        let b = test_bible();
        assert!(b.search("god so love the wrold", 10, 0).unwrap().is_empty());
        assert_eq!(refs(&b.search_closest("god so love the wrold", 10, 0).unwrap())[0], "John 3:16");
        assert!(b.search_closest("xylophone quartz", 10, 0).unwrap().is_empty());
        assert!(b.search_closest("", 10, 0).unwrap().is_empty());
    }

    #[test]
    fn a_twi_bible_uses_twi_names_and_plain_letter_search() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../scripts/schema.sql")).unwrap();
        // The build script writes the index with plain letters; the verse itself keeps its spelling.
        conn.execute_batch(
            "INSERT INTO meta VALUES ('Asante Twi Nkwa Asɛm', 'Asante Twi', 'tw-asante', 'credit');
             INSERT INTO verses VALUES (19, 23, 1, 'Awurade ne mʼahwɛfoɔ, hwee renhia me.');
             INSERT INTO verses_fts(rowid, text) SELECT rowid, 'Awurade ne m''ahwefoo, hwee renhia me.' FROM verses;",
        ).unwrap();
        let b = Bible::new(conn, "asante_twi".to_string()).unwrap();
        for query in ["m'ahwefoo", "mʼahwɛfoɔ", "ahwef"] {
            let found = b.search(query, 10, 0).unwrap();
            assert_eq!(refs(&found), ["Nnwom 23:1"], "{query}");
            assert_eq!((found[0].bible.as_str(), found[0].text.as_str()), ("asante_twi", "Awurade ne mʼahwɛfoɔ, hwee renhia me."));
        }
    }

    #[test]
    fn next_and_previous_verse() {
        let b = test_bible();
        let at = |s: &str| b.passage(&parse(s).unwrap()[0]).unwrap().remove(0);
        let next = |s: &str| b.adjacent(&at(s), true).unwrap().map(|v| refs(&[v])[0].clone());
        let prev = |s: &str| b.adjacent(&at(s), false).unwrap().map(|v| refs(&[v])[0].clone());
        assert_eq!(next("John 3:16").as_deref(), Some("John 3:17"));
        assert_eq!(next("John 3:18").as_deref(), Some("John 4:1")); // across chapters
        assert_eq!(next("John 4:2").as_deref(), Some("1 Corinthians 13:1")); // across books
        assert_eq!(next("1 Cor 13:1"), None); // last verse in the file
        assert_eq!(prev("John 4:1").as_deref(), Some("John 3:18"));
        assert_eq!(prev("John 3:15"), None);
    }

    #[test]
    fn recognises_a_quotation() {
        let b = test_bible();
        let quoted = |text: &str| b.quoted(text).unwrap().map(|(v, _)| refs(&[v])[0].clone());
        // Another translation's ending doesn't matter.
        assert_eq!(quoted("You know it: for God so loved the world, that he gave his one and only Son").as_deref(), Some("John 3:16"));
        assert_eq!(quoted("The world needs God and his Son"), None);
        assert_eq!(quoted("\"God AND ("), None);
        assert_eq!(quoted(""), None);
    }

    #[test]
    fn follows_a_chapter_that_is_read_aloud() {
        let bibles = [test_bible()];
        let along = |text: &str, now: u32| read_along(&bibles, text, (43, 3, now)).unwrap().map(|(verse, _)| verse);
        assert_eq!(along("Alright. So whosoever believeth in him, my gosh", 1), Some(15)); // too few words for a quotation
        assert_eq!(along("He that believeth on him is a dog", 16), Some(18));
        assert_eq!(along("into the world to a condiment", 1), None); // four short words
        assert_eq!(along("so he that believeth on the way", 1), Some(18)); // four, one of them telling
        assert_eq!(along("Though I speak with the tongues of men", 1), None); // another chapter
        assert_eq!(along("", 1), None);
        // The same words in two verses: the one that is being read or comes next, not one that was read before.
        bibles[0].conn.execute("INSERT INTO verses VALUES (43, 3, 36, 'He that believeth on him hath life.')", []).unwrap();
        assert_eq!(along("he that believeth on him", 16), Some(18));
        assert_eq!(along("he that believeth on him", 18), Some(18));
        assert_eq!(along("he that believeth on him", 20), Some(36));
    }

    #[test]
    fn full_text_search() {
        let b = test_bible();
        assert_eq!(refs(&b.search("loved world", 10, 0).unwrap()), ["John 3:16"]);
        assert_eq!(refs(&b.search("god lov", 10, 0).unwrap()), ["John 3:16"]); // half-typed last word
        assert_eq!(b.search("world", 10, 0).unwrap().len(), 2);
        assert_eq!(b.search("world", 1, 0).unwrap().len(), 1);
        assert_eq!(refs(&b.search("of", 10, 0).unwrap()), ["1 Corinthians 13:1"]);
        assert_eq!(b.search("th", 10, 46).unwrap()[0].book, 46, "the open book first");
        assert_eq!(b.search("th", 10, 43).unwrap()[0].book, 43);
        assert!(b.search("   ", 10, 0).unwrap().is_empty());
        // FTS5 syntax in user input must not error.
        assert!(b.search("\"God AND (", 10, 0).is_ok());
    }
}
