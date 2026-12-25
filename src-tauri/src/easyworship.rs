//! Reads songs out of EasyWorship 6 and 7. Titles are in Songs.db, lyrics (as RTF) in SongWords.db next to it.
//! Both are plain SQLite; they are opened read-only so a church's EasyWorship library is never touched.

use crate::songs::Song;
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::path::Path;

/// `songs_db` is the path of Songs.db, normally under
/// C:\Users\Public\Documents\Softouch\EasyWorship\...\Databases\Data
pub fn read(songs_db: &Path) -> Result<Vec<Song>, String> {
    let words_db = songs_db.with_file_name("SongWords.db");
    if !words_db.exists() {
        return Err(format!("SongWords.db must be in the same folder as {}. It holds the lyrics.", songs_db.display()));
    }
    read_databases(songs_db, &words_db).map_err(|e| format!("This does not look like an EasyWorship 6 or 7 song library ({e})."))
}

fn read_databases(songs_db: &Path, words_db: &Path) -> rusqlite::Result<Vec<Song>> {
    let titles = Connection::open_with_flags(songs_db, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let words = Connection::open_with_flags(words_db, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut list = titles.prepare("SELECT rowid, title FROM song")?;
    let mut lyrics = words.prepare("SELECT words FROM word WHERE song_id = ?1")?;

    let mut songs = Vec::new();
    let mut rows = list.query([])?;
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let title: Option<String> = row.get(1)?;
        // optional() turns "no such row" into None; the inner Option is a NULL in the column.
        let rtf: Option<Option<String>> = lyrics.query_row([id], |r| r.get(0)).optional()?;
        let text = rtf_to_text(&rtf.flatten().unwrap_or_default());
        if text.is_empty() {
            continue; // nothing to show
        }
        let title = title.unwrap_or_default().trim().to_string();
        let title = if title.is_empty() { "Untitled song".to_string() } else { title };
        songs.push(Song { id: 0, title, lyrics: text, theme: None });
    }
    Ok(songs)
}

/// The plain text of an RTF document: one line per paragraph, at most one empty line in a row.
/// Handles what lyrics need (paragraphs, accents, Unicode letters such as ɛ) and drops fonts, colours and pictures.
pub fn rtf_to_text(rtf: &str) -> String {
    if !rtf.trim_start().starts_with("{\\rtf") {
        return tidy(rtf);
    }
    let chars: Vec<char> = rtf.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut skip = false; // inside a group that is not text, e.g. the font table
    let mut fallback = 1; // \uc: how many stand-in characters follow each \u letter
    let mut stack = Vec::new(); // the two settings above, restored at the end of each { } group
    let mut ignore = 0; // stand-in characters still to drop

    while i < chars.len() {
        let c = chars[i];
        i += 1;
        // What this step adds to the text, if anything.
        let mut add: Option<char> = None;
        match c {
            '{' => stack.push((skip, fallback)),
            '}' => {
                if let Some(saved) = stack.pop() {
                    (skip, fallback) = saved;
                }
                ignore = 0;
            }
            '\r' | '\n' => {} // line breaks in the file itself mean nothing in RTF
            '\\' if i < chars.len() => {
                let c = chars[i];
                i += 1;
                if c.is_ascii_alphabetic() {
                    // A control word: letters, an optional number, and one optional space that belongs to it.
                    let start = i - 1;
                    while i < chars.len() && chars[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word: String = chars[start..i].iter().collect();
                    let start = i;
                    if i < chars.len() && chars[i] == '-' {
                        i += 1;
                    }
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    let number: Option<i32> = chars[start..i].iter().collect::<String>().parse().ok();
                    if i < chars.len() && chars[i] == ' ' {
                        i += 1;
                    }
                    match word.as_str() {
                        "par" | "line" => add = Some('\n'),
                        "tab" => add = Some(' '),
                        "lquote" => add = Some('‘'),
                        "rquote" => add = Some('’'),
                        "ldblquote" => add = Some('“'),
                        "rdblquote" => add = Some('”'),
                        "endash" => add = Some('–'),
                        "emdash" => add = Some('—'),
                        "bullet" => add = Some('•'),
                        "uc" => fallback = number.unwrap_or(1).max(0),
                        "u" => {
                            // Letters above 32767 are written as negative numbers.
                            let n = number.unwrap_or(0);
                            let letter = char::from_u32(if n < 0 { n + 65536 } else { n } as u32);
                            if let (Some(letter), false) = (letter, skip) {
                                out.push(letter);
                            }
                            ignore = fallback;
                            continue;
                        }
                        "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "object" | "header" | "footer" => skip = true,
                        _ => {} // formatting
                    }
                    if add.is_some() {
                        ignore = 0; // a real break ends the stand-in characters
                    }
                } else {
                    match c {
                        '\'' => {
                            // \'e9 is one byte in the Windows-1252 code page.
                            let hex: String = chars[i..chars.len().min(i + 2)].iter().collect();
                            i += hex.chars().count();
                            add = u8::from_str_radix(&hex, 16).ok().map(windows_1252);
                        }
                        '*' => skip = true, // "ignore this group if you don't know it"
                        '~' => add = Some(' '),
                        '\r' | '\n' => add = Some('\n'),
                        '\\' | '{' | '}' => add = Some(c),
                        _ => {}
                    }
                }
            }
            _ => add = Some(c),
        }
        if let Some(letter) = add {
            if ignore > 0 {
                ignore -= 1;
            } else if !skip {
                out.push(letter);
            }
        }
    }
    tidy(&out)
}

/// Trims every line and keeps at most one empty line in a row, because an empty line starts a new slide.
fn tidy(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim) {
        if !line.is_empty() || lines.last().is_some_and(|last| !last.is_empty()) {
            lines.push(line);
        }
    }
    lines.join("\n").trim().to_string()
}

/// Windows-1252 is Latin-1 except for these.
fn windows_1252(byte: u8) -> char {
    match byte {
        0x80 => '€', 0x82 => '‚', 0x84 => '„', 0x85 => '…', 0x8A => 'Š', 0x8C => 'Œ', 0x8E => 'Ž',
        0x91 => '‘', 0x92 => '’', 0x93 => '“', 0x94 => '”', 0x95 => '•', 0x96 => '–', 0x97 => '—',
        0x9A => 'š', 0x9C => 'œ', 0x9E => 'ž', 0x9F => 'Ÿ',
        _ => byte as char,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtf_keeps_the_words_and_drops_the_formatting() {
        let rtf = r"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fnil Tahoma;}{\f1 Arial;}}{\colortbl ;\red255\green255\blue255;}
{\*\generator Riched20;}\viewkind4\uc1\pard\cf1\f0\fs40 Verse 1\par
Amazing grace, \b how sweet\b0  the sound\line That saved a wretch\par
\par
\par
Chorus\par
I\rquote ve been set free, caf\'e9 \{yes\}\par}";
        assert_eq!(
            rtf_to_text(rtf),
            "Verse 1\nAmazing grace, how sweet the sound\nThat saved a wretch\n\nChorus\nI’ve been set free, café {yes}"
        );
    }

    #[test]
    fn rtf_twi_letters() {
        // ɛ = 603, ɔ = 596, Ɔ = 390; "?" and \'3f are the stand-ins for programs without Unicode.
        assert_eq!(rtf_to_text(r"{\rtf1\uc1 Y\u603?da wo ase, \u390\'3fsoro}"), "Yɛda wo ase, Ɔsoro");
        assert_eq!(rtf_to_text(r"{\rtf1{\uc0 \u596 k}\u596?k}"), "ɔkɔk");
    }

    #[test]
    fn plain_text_and_broken_rtf_do_not_panic() {
        assert_eq!(rtf_to_text("Just words\r\n\r\n\r\nMore"), "Just words\n\nMore");
        for broken in [r"{\rtf1 a\", r"{\rtf1 a\'", r"{\rtf1 a\'z", r"{\rtf1 }}}a", r"{\rtf1\u", ""] {
            rtf_to_text(broken);
        }
    }

    #[test]
    fn reads_a_library_with_easyworships_own_sort_order() {
        // tests/easyworship/ is made by scripts/make_easyworship_fixture.py. Its columns use the UTF8_U_CI
        // collation that only EasyWorship itself knows, which must not stop us reading the titles.
        let songs = read(Path::new("tests/easyworship/Songs.db")).unwrap();
        let titles: Vec<&str> = songs.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["Amazing Grace", "Yɛda Wo Ase"], "a song without lyrics is left out");
        assert_eq!(songs[0].lyrics, "Verse 1\nAmazing grace\n\nChorus\nMy chains are gone");
        assert_eq!(songs[1].lyrics, "Yɛda wo ase");
    }

    #[test]
    fn explains_a_missing_lyrics_file() {
        assert!(read(Path::new("bibles/Songs.db")).unwrap_err().contains("SongWords.db"));
    }
}
