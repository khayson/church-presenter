//! Transcripts of what was heard while listening: one SQLite file in the app's data folder.
//! Each phrase is written as it is heard, so a crash or a power cut loses nothing. The sound itself is never kept.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::path::Path;

/// Stopping for less than this (a song, another microphone, a restart) carries on in the same transcript.
/// shortcut: two services less than half an hour apart become one; add a "new transcript" button if that happens.
const PAUSE: i64 = 30 * 60;

#[derive(Debug, Serialize, PartialEq)]
pub struct Sermon {
    pub id: i64,
    pub title: String, // empty until somebody names it; the date is shown instead
    pub started: i64,  // seconds since 1970, like every time here
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Line {
    pub at: i64,
    pub text: String,
    pub verses: Vec<String>, // "John 3:16", the passages heard in this phrase
}

pub struct Sermons {
    conn: Connection,
}

impl Sermons {
    /// Opens the transcripts, creating the file and tables the first time.
    pub fn open(path: &Path) -> rusqlite::Result<Sermons> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS sermons (id INTEGER PRIMARY KEY, title TEXT NOT NULL, started INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS lines (id INTEGER PRIMARY KEY, sermon INTEGER NOT NULL, at INTEGER NOT NULL,
                                               text TEXT NOT NULL, verses TEXT NOT NULL);
             CREATE INDEX IF NOT EXISTS lines_by_sermon ON lines (sermon);",
        )?;
        Ok(Sermons { conn })
    }

    /// Adds a phrase to the sermon that is going on, or starts a new one.
    pub fn add(&mut self, now: i64, text: &str, verses: &[String]) -> rusqlite::Result<()> {
        // A transaction: a new sermon is never left without its first line.
        let tx = self.conn.transaction()?;
        let going_on: Option<i64> = tx
            .query_row("SELECT sermon FROM lines WHERE at > ?1 ORDER BY id DESC LIMIT 1", [now - PAUSE], |r| r.get(0))
            .optional()?; // no such line is None, not an error
        let sermon = match going_on {
            Some(id) => id,
            None => {
                tx.execute("INSERT INTO sermons (title, started) VALUES ('', ?1)", [now])?;
                tx.last_insert_rowid()
            }
        };
        tx.execute(
            "INSERT INTO lines (sermon, at, text, verses) VALUES (?1, ?2, ?3, ?4)",
            params![sermon, now, text, verses.join("\n")],
        )?;
        tx.commit()
    }

    /// Sermons with these words in the title or the transcript (all when it is empty), newest first.
    pub fn list(&self, query: &str) -> rusqlite::Result<Vec<Sermon>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, started FROM sermons s
             WHERE title LIKE ?1 OR EXISTS (SELECT 1 FROM lines WHERE sermon = s.id AND (text LIKE ?1 OR verses LIKE ?1))
             ORDER BY started DESC LIMIT 1000",
        )?;
        let rows = stmt.query_map([format!("%{}%", query.trim())], |r| {
            Ok(Sermon { id: r.get(0)?, title: r.get(1)?, started: r.get(2)? })
        })?;
        rows.collect()
    }

    pub fn lines(&self, id: i64) -> rusqlite::Result<Vec<Line>> {
        let mut stmt = self.conn.prepare("SELECT at, text, verses FROM lines WHERE sermon = ?1 ORDER BY id")?;
        let rows = stmt.query_map([id], |r| {
            let verses: String = r.get(2)?;
            Ok(Line { at: r.get(0)?, text: r.get(1)?, verses: verses.lines().map(String::from).collect() })
        })?;
        rows.collect()
    }

    pub fn rename(&self, id: i64, title: &str) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE sermons SET title = ?1 WHERE id = ?2", params![title.trim(), id])?;
        Ok(())
    }

    /// Replaces the phrases heard from one time to another (both included) by corrected words. The verses heard there are kept.
    /// Without words the phrases are taken out, verses too.
    pub fn correct(&mut self, id: i64, from: i64, to: i64, text: &str) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        let here = "sermon = ?1 AND at BETWEEN ?2 AND ?3";
        if !text.trim().is_empty() {
            // The first phrase gets all the words; min(id) is NULL, and nothing changes, when there is none.
            let mut verses: Vec<String> = Vec::new();
            {
                let mut stmt = tx.prepare(&format!("SELECT verses FROM lines WHERE {here} ORDER BY id"))?;
                let rows = stmt.query_map([id, from, to], |r| r.get::<_, String>(0))?;
                for row in rows {
                    for verse in row?.lines() {
                        if !verses.iter().any(|v| v == verse) {
                            verses.push(verse.to_string());
                        }
                    }
                }
            } // stmt ends here, so that the transaction can be finished below
            tx.execute(
                &format!("UPDATE lines SET text = ?4, verses = ?5 WHERE id = (SELECT min(id) FROM lines WHERE {here})"),
                params![id, from, to, text.trim(), verses.join("\n")],
            )?;
            tx.execute(
                &format!("DELETE FROM lines WHERE {here} AND id > (SELECT min(id) FROM lines WHERE {here})"),
                [id, from, to],
            )?;
        } else {
            tx.execute(&format!("DELETE FROM lines WHERE {here}"), [id, from, to])?;
        }
        tx.commit()
    }

    pub fn delete(&mut self, id: i64) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM lines WHERE sermon = ?1", [id])?;
        tx.execute("DELETE FROM sermons WHERE id = ?1", [id])?;
        tx.commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sermons() -> Sermons {
        Sermons::open(Path::new(":memory:")).unwrap()
    }

    #[test]
    fn a_short_pause_stays_in_the_same_sermon() {
        let mut s = sermons();
        s.add(1000, "Open to John 3:16.", &["John 3:16".into(), "Psalms 23:1".into()]).unwrap();
        s.add(1000 + PAUSE - 1, "Amen.", &[]).unwrap();
        s.add(1000 + 3 * PAUSE, "Good evening.", &[]).unwrap();
        let list = s.list("").unwrap();
        assert_eq!(list.iter().map(|x| x.started).collect::<Vec<_>>(), [1000 + 3 * PAUSE, 1000]); // newest first
        let first = s.lines(list[1].id).unwrap();
        assert_eq!(first.len(), 2);
        assert_eq!(first[0], Line { at: 1000, text: "Open to John 3:16.".into(), verses: vec!["John 3:16".into(), "Psalms 23:1".into()] });
        assert!(first[1].verses.is_empty());
    }

    #[test]
    fn corrected_words_take_the_place_of_a_few_phrases() {
        let mut s = sermons();
        s.add(1000, "Open to Jon", &["John 3:16".into()]).unwrap();
        s.add(1010, "three sixteen", &["John 3:16".into(), "Psalms 23:1".into()]).unwrap();
        s.add(1070, "Amen.", &[]).unwrap();
        let id = s.list("").unwrap()[0].id;
        s.correct(id, 1000, 1010, " Open to John 3:16. ").unwrap();
        let lines = s.lines(id).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], Line { at: 1000, text: "Open to John 3:16.".into(), verses: vec!["John 3:16".into(), "Psalms 23:1".into()] });
        assert_eq!(lines[1].text, "Amen.");
        s.correct(id, 1070, 1070, "").unwrap();
        assert_eq!(s.lines(id).unwrap().len(), 1);
        s.correct(id + 1, 0, 5000, "Another sermon").unwrap(); // nothing there, nothing added
        assert_eq!(s.lines(id).unwrap()[0].text, "Open to John 3:16.");
    }

    #[test]
    fn find_rename_delete() {
        let mut s = sermons();
        s.add(1000, "Grace is free.", &["Romans 6:23".into()]).unwrap();
        s.add(1000 + 2 * PAUSE, "Yɛda wo ase.", &[]).unwrap();
        let id = s.list("GRACE").unwrap()[0].id;
        assert_eq!(s.list("Romans 6").unwrap()[0].id, id);
        assert_eq!(s.list("Yɛda").unwrap().len(), 1);
        s.rename(id, " Free gift ").unwrap();
        assert_eq!(s.list("free gift").unwrap()[0].title, "Free gift");
        s.delete(id).unwrap();
        assert!(s.lines(id).unwrap().is_empty());
        assert_eq!(s.list("").unwrap().len(), 1); // the other one is still there
    }
}
