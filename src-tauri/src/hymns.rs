//! The hymn book that comes with the app: old hymns whose words are free for everybody (hymns.txt).

use crate::songs::Song;

const HYMNS: &str = include_str!("hymns.txt");

/// Every hymn as a song that is not saved yet.
pub fn all() -> Vec<Song> {
    let text = HYMNS.replace('\r', ""); // git may have given the file Windows line ends
    // What stands before the first "# " explains the file.
    text.split("\n# ").skip(1).filter_map(|hymn| {
        let (heading, lyrics) = hymn.split_once('\n')?;
        let (title, _writers) = heading.split_once(" | ")?;
        Some(Song { id: 0, title: title.into(), lyrics: lyrics.trim().into(), theme: None })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hymn_is_read() {
        let hymns = all();
        assert_eq!(hymns.len(), HYMNS.lines().filter(|l| l.starts_with("# ")).count());
        assert!(hymns.len() > 100);
        let grace = hymns.iter().find(|h| h.title == "Amazing Grace").unwrap();
        assert!(grace.lyrics.starts_with("Verse 1\nAmazing grace"));
        for h in &hymns {
            assert!(!h.lyrics.is_empty() && !h.lyrics.contains('|'), "{}", h.title);
            // More than six lines (and the name of the part) are too small to read on the screen.
            assert!(h.lyrics.split("\n\n").all(|slide| slide.lines().count() <= 7), "{}", h.title);
        }
    }

    #[test]
    fn every_writer_died_at_least_70_years_ago() {
        for heading in HYMNS.lines().filter(|l| l.starts_with("# ")) {
            let writers = heading.split_once(" | ").expect(heading).1;
            // Every number of four digits in the heading is a year.
            let years: Vec<u32> = writers.split(|c: char| !c.is_ascii_digit()).filter(|n| n.len() == 4).map(|n| n.parse().unwrap()).collect();
            assert!(!years.is_empty() && years.iter().all(|y| *y <= 1955), "{heading}");
        }
    }
}
