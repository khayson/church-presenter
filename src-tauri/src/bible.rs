//! One Bible translation stored in its own SQLite file (schema: scripts/schema.sql).

use crate::reference::{Reference, BOOKS};
use rusqlite::{Connection, OpenFlags, Row};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Verse {
    pub book_name: String,
    pub chapter: u32,
    pub verse: u32,
    pub text: String,
}

pub struct Bible {
    conn: Connection,
}

const COLUMNS: &str = "v.book, v.chapter, v.verse, v.text";

fn to_verse(row: &Row) -> rusqlite::Result<Verse> {
    let book: usize = row.get(0)?;
    Ok(Verse {
        book_name: BOOKS[book - 1].to_string(),
        chapter: row.get(1)?,
        verse: row.get(2)?,
        text: row.get(3)?,
    })
}

impl Bible {
    pub fn open(path: &Path) -> rusqlite::Result<Bible> {
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Ok(Bible { conn })
    }

    /// A single verse, a range, or a whole chapter, depending on the reference.
    pub fn passage(&self, r: &Reference) -> rusqlite::Result<Vec<Verse>> {
        let start = r.verse_start.unwrap_or(1);
        let end = r.verse_end.or(r.verse_start).unwrap_or(u32::MAX);
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM verses v
             WHERE v.book = ?1 AND v.chapter = ?2 AND v.verse BETWEEN ?3 AND ?4 ORDER BY v.verse"
        ))?;
        // query_map runs the query and converts each row; collect stops at the first error.
        let rows = stmt.query_map((r.book, r.chapter, start, end), to_verse)?;
        rows.collect()
    }

    /// Full-text search, best matches first. Every word must appear in the verse.
    pub fn search(&self, query: &str, limit: u32) -> rusqlite::Result<Vec<Verse>> {
        // Quote each word so FTS5 syntax characters typed by the operator can't break the query.
        let fts_query: Vec<String> = query.split_whitespace()
            .map(|w| format!("\"{}\"", w.replace('"', "\"\"")))
            .collect();
        if fts_query.is_empty() {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM verses_fts JOIN verses v ON v.rowid = verses_fts.rowid
             WHERE verses_fts MATCH ?1 ORDER BY rank LIMIT ?2"
        ))?;
        let rows = stmt.query_map((fts_query.join(" "), limit), to_verse)?;
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::parse;

    fn test_bible() -> Bible {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../scripts/schema.sql")).unwrap();
        conn.execute_batch(
            "INSERT INTO verses VALUES
               (43, 3, 15, 'That whosoever believeth in him should not perish.'),
               (43, 3, 16, 'For God so loved the world, that he gave his only begotten Son.'),
               (43, 3, 17, 'For God sent not his Son into the world to condemn the world.'),
               (43, 3, 18, 'He that believeth on him is not condemned.'),
               (46, 13, 1, 'Though I speak with the tongues of men and of angels.');
             INSERT INTO verses_fts(verses_fts) VALUES('rebuild');",
        ).unwrap();
        Bible { conn }
    }

    fn refs(verses: &[Verse]) -> Vec<String> {
        verses.iter().map(|v| format!("{} {}:{}", v.book_name, v.chapter, v.verse)).collect()
    }

    #[test]
    fn looks_up_verse_range_and_chapter() {
        let b = test_bible();
        assert_eq!(refs(&b.passage(&parse("John 3:16").unwrap()).unwrap()), ["John 3:16"]);
        assert_eq!(refs(&b.passage(&parse("Jn 3:16-18").unwrap()).unwrap()), ["John 3:16", "John 3:17", "John 3:18"]);
        assert_eq!(b.passage(&parse("John 3").unwrap()).unwrap().len(), 4);
        assert_eq!(refs(&b.passage(&parse("1 Cor 13").unwrap()).unwrap()), ["1 Corinthians 13:1"]);
        assert!(b.passage(&parse("John 9:99").unwrap()).unwrap().is_empty());
    }

    #[test]
    fn full_text_search() {
        let b = test_bible();
        assert_eq!(refs(&b.search("loved world", 10).unwrap()), ["John 3:16"]);
        assert_eq!(b.search("world", 10).unwrap().len(), 2);
        assert_eq!(b.search("world", 1).unwrap().len(), 1);
        assert!(b.search("   ", 10).unwrap().is_empty());
        // FTS5 syntax in user input must not error.
        assert!(b.search("\"God AND (", 10).is_ok());
    }
}
