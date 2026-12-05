//! Parses references like "John 3:16", "Jn 3:16-18", "1 Cor 13", "Yohane 3:16".

/// Canonical English book names; index + 1 is the book number stored in the database.
pub const BOOKS: [&str; 66] = [
    "Genesis", "Exodus", "Leviticus", "Numbers", "Deuteronomy", "Joshua", "Judges", "Ruth",
    "1 Samuel", "2 Samuel", "1 Kings", "2 Kings", "1 Chronicles", "2 Chronicles", "Ezra",
    "Nehemiah", "Esther", "Job", "Psalms", "Proverbs", "Ecclesiastes", "Song of Solomon",
    "Isaiah", "Jeremiah", "Lamentations", "Ezekiel", "Daniel", "Hosea", "Joel", "Amos",
    "Obadiah", "Jonah", "Micah", "Nahum", "Habakkuk", "Zephaniah", "Haggai", "Zechariah",
    "Malachi", "Matthew", "Mark", "Luke", "John", "Acts", "Romans", "1 Corinthians",
    "2 Corinthians", "Galatians", "Ephesians", "Philippians", "Colossians",
    "1 Thessalonians", "2 Thessalonians", "1 Timothy", "2 Timothy", "Titus", "Philemon",
    "Hebrews", "James", "1 Peter", "2 Peter", "1 John", "2 John", "3 John", "Jude",
    "Revelation",
];

/// Names that are not a prefix of the English name: common abbreviations and Twi names.
// shortcut: only the Twi names we are sure of; add the full list from a Bible Society of Ghana source.
const ALIASES: [(&str, u8); 9] = [
    ("Jn", 43), ("Jhn", 43), ("Mt", 40), ("Mk", 41), ("Lk", 42),
    ("Mateo", 40), ("Marko", 41), ("Luka", 42), ("Yohane", 43),
];

#[derive(Debug, PartialEq)]
pub struct Reference {
    pub book: u8,
    pub chapter: u32,
    pub verse_start: Option<u32>, // None = whole chapter
    pub verse_end: Option<u32>,   // None = single verse (or whole chapter)
}

/// "1 Cor." -> "1cor", so spacing, dots and case don't matter.
fn normalize(name: &str) -> String {
    name.chars().filter(|c| !c.is_whitespace() && *c != '.').flat_map(char::to_lowercase).collect()
}

/// Exact match wins; otherwise the first book (in Bible order) whose name starts with the input.
pub fn find_book(name: &str) -> Option<u8> {
    let input = normalize(name);
    if input.is_empty() {
        return None;
    }
    // Every (name, number) pair: the 66 English names, then the aliases.
    let all: Vec<(String, u8)> = BOOKS.iter().enumerate()
        .map(|(i, b)| (normalize(b), i as u8 + 1))
        .chain(ALIASES.iter().map(|(a, n)| (normalize(a), *n)))
        .collect();
    all.iter().find(|(n, _)| *n == input)
        .or_else(|| all.iter().find(|(n, _)| n.starts_with(&input)))
        .map(|(_, num)| *num)
}

// shortcut: no cross-chapter ranges ("John 3:16-4:2") or verse lists ("3:16,18"); add when operators ask.
pub fn parse(input: &str) -> Option<Reference> {
    // The last space separates the book ("1 Cor") from the numbers ("13:4-7").
    let (book, numbers) = input.trim().rsplit_once(' ')?;
    let book = find_book(book)?;
    let (chapter, verses) = match numbers.split_once(':') {
        Some((c, v)) => (c, Some(v)),
        None => (numbers, None),
    };
    let chapter: u32 = chapter.parse().ok()?;
    let (verse_start, verse_end) = match verses {
        None => (None, None),
        Some(v) => match v.split_once('-') {
            None => (Some(v.parse().ok()?), None),
            Some((a, b)) => {
                let (a, b): (u32, u32) = (a.parse().ok()?, b.parse().ok()?);
                if b < a {
                    return None;
                }
                (Some(a), Some(b))
            }
        },
    };
    Some(Reference { book, chapter, verse_start, verse_end })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(book: u8, chapter: u32, start: Option<u32>, end: Option<u32>) -> Option<Reference> {
        Some(Reference { book, chapter, verse_start: start, verse_end: end })
    }

    #[test]
    fn parses_the_required_forms() {
        assert_eq!(parse("John 3:16"), r(43, 3, Some(16), None));
        assert_eq!(parse("Jn 3:16-18"), r(43, 3, Some(16), Some(18)));
        assert_eq!(parse("1 Cor 13"), r(46, 13, None, None));
        assert_eq!(parse("Yohane 3:16"), r(43, 3, Some(16), None));
    }

    #[test]
    fn tolerates_case_dots_and_spacing() {
        assert_eq!(parse("  john 3:16 "), r(43, 3, Some(16), None));
        assert_eq!(parse("1cor. 13:4"), r(46, 13, Some(4), None));
        assert_eq!(parse("Song of Solomon 2:1"), r(22, 2, Some(1), None));
        assert_eq!(parse("Ps 23"), r(19, 23, None, None));
        assert_eq!(parse("1 John 4:8"), r(62, 4, Some(8), None));
    }

    #[test]
    fn rejects_non_references() {
        assert_eq!(parse("Jesus wept"), None);
        assert_eq!(parse("love 3"), None);
        assert_eq!(parse("John"), None);
        assert_eq!(parse("John 3:18-16"), None);
        assert_eq!(parse("John x:1"), None);
        assert_eq!(parse(""), None);
    }
}
