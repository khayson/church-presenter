"""Builds the two small databases that the EasyWorship import test reads.

They copy the parts of EasyWorship 6/7's Songs.db and SongWords.db that the import uses,
including the UTF8_U_CI collation, which plain SQLite does not know.
"""
import sqlite3
from pathlib import Path

folder = Path(__file__).parent.parent / "src-tauri" / "tests" / "easyworship"
folder.mkdir(parents=True, exist_ok=True)


def create(name, sql, insert, rows):
    path = folder / name
    path.unlink(missing_ok=True)
    db = sqlite3.connect(path)
    db.create_collation("UTF8_U_CI", lambda a, b: (a.lower() > b.lower()) - (a.lower() < b.lower()))
    db.executescript(sql)
    db.executemany(insert, rows)
    db.commit()
    db.close()


create(
    "Songs.db",
    """CREATE TABLE song (rowid integer PRIMARY KEY AUTOINCREMENT NOT NULL, title text COLLATE UTF8_U_CI NOT NULL,
         author text COLLATE UTF8_U_CI, copyright text COLLATE UTF8_U_CI);
       CREATE INDEX song_title ON song (title);""",
    "INSERT INTO song (rowid, title) VALUES (?, ?)",
    [(1, "Amazing Grace"), (2, "Yɛda Wo Ase"), (3, "No lyrics")],
)
create(
    "SongWords.db",
    "CREATE TABLE word (rowid integer PRIMARY KEY AUTOINCREMENT NOT NULL, song_id integer NOT NULL, words rtf NOT NULL);",
    "INSERT INTO word (song_id, words) VALUES (?, ?)",
    [
        (1, r"{\rtf1\ansi{\fonttbl{\f0 Tahoma;}}\pard Verse 1\par Amazing grace\par \par Chorus\par My chains are gone\par}"),
        (2, r"{\rtf1\ansi\uc1 Y\u603?da wo ase\par}"),
    ],
)
