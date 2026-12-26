//! The church's song library: one SQLite file in the app's data folder, so it survives updates and can be backed up.
//! Announcements and other texts are the same shape, so they use the same code with a file of their own (texts.sqlite).

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Lyrics are plain text: a blank line starts a new slide, and a first line such as "Chorus" or "[Verse 2]" labels it.
/// Splitting into slides happens in the UI (songItem in ui/src/types.ts).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Song {
    pub id: i64, // 0 = not saved yet
    pub title: String,
    pub lyrics: String,
    #[serde(default)]
    pub theme: Option<i64>, // its own look; None = the theme chosen for its kind
}

pub struct Songs {
    conn: Connection,
}

impl Songs {
    /// Opens the library, creating the file and table the first time.
    pub fn open(path: &Path) -> rusqlite::Result<Songs> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS songs (id INTEGER PRIMARY KEY, title TEXT NOT NULL, lyrics TEXT NOT NULL)",
        )?;
        // Libraries made before a song could have its own look don't have this column yet.
        if conn.prepare("SELECT theme FROM songs").is_err() {
            conn.execute("ALTER TABLE songs ADD COLUMN theme INTEGER", [])?;
        }
        Ok(Songs { conn })
    }

    /// Songs whose title or lyrics contain the query (all songs when it is empty), by title.
    pub fn list(&self, query: &str) -> rusqlite::Result<Vec<Song>> {
        let pattern = format!("%{}%", query.trim());
        let mut stmt = self.conn.prepare(
            "SELECT id, title, lyrics, theme FROM songs WHERE title LIKE ?1 OR lyrics LIKE ?1 ORDER BY title COLLATE NOCASE LIMIT 1000",
        )?;
        // query_map runs the statement and turns each row into a Song; collect gathers them, stopping at the first error.
        let rows = stmt.query_map([pattern], |r| Ok(Song { id: r.get(0)?, title: r.get(1)?, lyrics: r.get(2)?, theme: r.get(3)? }))?;
        rows.collect()
    }

    /// Inserts a new song (id 0) or updates an existing one, and returns its id.
    pub fn save(&self, song: &Song) -> rusqlite::Result<i64> {
        if song.id == 0 {
            self.conn.execute("INSERT INTO songs (title, lyrics, theme) VALUES (?1, ?2, ?3)", params![song.title, song.lyrics, song.theme])?;
            Ok(self.conn.last_insert_rowid())
        } else {
            self.conn.execute("UPDATE songs SET title = ?1, lyrics = ?2, theme = ?3 WHERE id = ?4", params![song.title, song.lyrics, song.theme, song.id])?;
            Ok(song.id)
        }
    }

    /// Adds imported songs and returns how many were new; a song already here with the same title and lyrics is skipped.
    pub fn import(&mut self, songs: &[Song]) -> rusqlite::Result<usize> {
        // A transaction: either every song goes in or, on an error, none does.
        let tx = self.conn.transaction()?;
        let mut added = 0;
        for song in songs {
            added += tx.execute(
                "INSERT INTO songs (title, lyrics) SELECT ?1, ?2
                 WHERE NOT EXISTS (SELECT 1 FROM songs WHERE title = ?1 AND lyrics = ?2)",
                params![song.title, song.lyrics],
            )?;
        }
        tx.commit()?;
        Ok(added)
    }

    /// Adds the hymns whose title isn't here yet and returns how many: one that the church has changed is left alone.
    pub fn add_hymns(&mut self) -> rusqlite::Result<usize> {
        let tx = self.conn.transaction()?;
        let mut added = 0;
        for hymn in crate::hymns::all() {
            added += tx.execute(
                "INSERT INTO songs (title, lyrics) SELECT ?1, ?2 WHERE NOT EXISTS (SELECT 1 FROM songs WHERE title = ?1 COLLATE NOCASE)",
                params![hymn.title, hymn.lyrics],
            )?;
        }
        tx.commit()?;
        Ok(added)
    }

    pub fn delete(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM songs WHERE id = ?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> Songs {
        Songs::open(Path::new(":memory:")).unwrap()
    }

    fn song(title: &str, lyrics: &str) -> Song {
        Song { id: 0, title: title.into(), lyrics: lyrics.into(), theme: None }
    }

    #[test]
    fn save_list_update_delete() {
        let songs = library();
        let id = songs.save(&song("Amazing Grace", "Amazing grace, how sweet the sound")).unwrap();
        songs.save(&song("Agnus Dei", "Alleluia")).unwrap();

        // Sorted by title, and found by title or by words in the lyrics, ignoring case.
        let titles: Vec<String> = songs.list("").unwrap().into_iter().map(|s| s.title).collect();
        assert_eq!(titles, ["Agnus Dei", "Amazing Grace"]);
        assert_eq!(songs.list("SWEET").unwrap()[0].id, id);
        assert!(songs.list("nothing like this").unwrap().is_empty());

        songs.save(&Song { id, title: "Amazing Grace".into(), lyrics: "Was blind but now I see".into(), theme: Some(3) }).unwrap();
        assert_eq!(songs.list("blind").unwrap()[0].theme, Some(3));
        assert_eq!(songs.list("").unwrap().len(), 2, "update must not add a row");

        songs.delete(id).unwrap();
        assert_eq!(songs.list("").unwrap().len(), 1);
    }

    #[test]
    fn importing_twice_adds_nothing_the_second_time() {
        let mut songs = library();
        let new = [song("Agnus Dei", "Alleluia"), song("Agnus Dei", "Another version")];
        assert_eq!(songs.import(&new).unwrap(), 2);
        assert_eq!(songs.import(&new).unwrap(), 0);
        assert_eq!(songs.list("").unwrap().len(), 2);
    }

    #[test]
    fn the_hymn_book_leaves_the_churchs_own_version_alone() {
        let mut songs = library();
        songs.save(&song("amazing grace", "Our own words")).unwrap();
        let added = songs.add_hymns().unwrap();
        assert_eq!(added, crate::hymns::all().len() - 1);
        assert_eq!(songs.list("Our own words").unwrap().len(), 1);
        assert_eq!(songs.add_hymns().unwrap(), 0);
    }

    #[test]
    fn keeps_twi_letters() {
        let songs = library();
        songs.save(&song("Ɔsoro Hene", "Yɛda wo ase")).unwrap();
        assert_eq!(songs.list("Yɛda").unwrap()[0].title, "Ɔsoro Hene");
    }

    #[test]
    fn a_library_from_before_themes_opens_with_its_songs() {
        let path = std::env::temp_dir().join(format!("songs-old-{}.sqlite", std::process::id()));
        Connection::open(&path).unwrap().execute_batch(
            "CREATE TABLE songs (id INTEGER PRIMARY KEY, title TEXT NOT NULL, lyrics TEXT NOT NULL);
             INSERT INTO songs (title, lyrics) VALUES ('Agnus Dei', 'Alleluia')",
        ).unwrap();
        let mut song = Songs::open(&path).unwrap().list("").unwrap().remove(0);
        assert_eq!((song.title.as_str(), song.theme), ("Agnus Dei", None));
        song.theme = Some(2);
        let songs = Songs::open(&path).unwrap(); // the second time the column is already there
        songs.save(&song).unwrap();
        assert_eq!(songs.list("").unwrap()[0].theme, Some(2));
        drop(songs); // Windows can't remove a file that is open
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn library_survives_reopening() {
        let path = std::env::temp_dir().join(format!("songs-test-{}.sqlite", std::process::id()));
        Songs::open(&path).unwrap().save(&song("Blessed Assurance", "Jesus is mine")).unwrap();
        assert_eq!(Songs::open(&path).unwrap().list("").unwrap().len(), 1);
        std::fs::remove_file(&path).unwrap();
    }
}
