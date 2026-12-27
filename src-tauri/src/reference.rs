//! Parses references like "John 3:16", "Jn 3:16-18", "1 Cor 13", "john 3 16",
//! "John 3:16-4:2" and Asante Twi names like "Yohane 3:16" or "Asomafoo 2:1".

use std::collections::BTreeSet;
use std::sync::LazyLock;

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

/// English abbreviations that are not a prefix of the full name.
const ABBREVIATIONS: [(&str, u8); 5] = [("Jn", 43), ("Jhn", 43), ("Mt", 40), ("Mk", 41), ("Lk", 42)];

/// Local-language names, one row per book in Bible order: english,name,alt (alt may be empty).
const NAME_FILES: [&str; 3] = [
    include_str!("../../scripts/twi_books.csv"),     // Asante Twi
    include_str!("../../scripts/fante_books.csv"),   // Fante (Mfantse)
    include_str!("../../scripts/akuapem_books.csv"), // Akuapem Twi
];

/// Every (normalized name, book number): English names first, so English wins prefix ties.
// LazyLock builds the list once, the first time it is used.
static NAMES: LazyLock<Vec<(String, u8)>> = LazyLock::new(|| {
    let mut names: Vec<(String, u8)> = BOOKS.iter().enumerate()
        .map(|(i, b)| (normalize(b), i as u8 + 1))
        .collect();
    names.extend(ABBREVIATIONS.iter().map(|(a, n)| (normalize(a), *n)));
    for file in NAME_FILES {
        for (i, line) in file.lines().skip(1).enumerate() {
            for name in line.split(',').skip(1).filter(|n| !n.trim().is_empty()) {
                names.push((normalize(name), i as u8 + 1));
            }
        }
    }
    names
});

#[derive(Debug, PartialEq)]
pub struct Reference {
    pub book: u8,
    pub chapter: u32,
    pub verse: Option<u32>,      // None = whole chapter
    pub end: Option<(u32, u32)>, // last (chapter, verse) of a range; None = single verse or chapter
}

/// Swaps ɛ, ɔ and curly apostrophes for the letters on an ordinary keyboard. The Bible index is written the same way.
pub fn plain_letters(text: &str) -> String {
    text.chars()
        .map(|c| match c { 'ɛ' | 'Ɛ' => 'e', 'ɔ' | 'Ɔ' => 'o', 'ʼ' | '’' => '\'', _ => c })
        .collect()
}

/// "1 Cor." -> "1cor", "Asomafoɔ" -> "asomafoo": spacing, dots, case, ɛ and ɔ don't matter.
fn normalize(name: &str) -> String {
    plain_letters(name).chars()
        .filter(|c| !c.is_whitespace() && *c != '.')
        .flat_map(char::to_lowercase)
        .collect()
}

/// An exact name wins ("Nnwom" = Psalms even though "Nnwom Mu Dwom" starts with it);
/// otherwise the first book (English before Twi, Bible order) whose name starts with the input.
pub fn find_book(name: &str) -> Option<u8> {
    let input = normalize(name);
    if input.is_empty() {
        return None;
    }
    exact_book(name).or_else(|| NAMES.iter().find(|(n, _)| n.starts_with(&input)).map(|(_, num)| *num))
}

/// The book with exactly this name, in any of the languages.
pub fn exact_book(name: &str) -> Option<u8> {
    let input = normalize(name);
    NAMES.iter().find(|(n, _)| *n == input).map(|(_, num)| *num)
}

/// Every book with a name that starts with the input, in Bible order. The number may be left out: "Cor" finds both letters.
pub fn matching_books(name: &str) -> Vec<u8> {
    let input = normalize(name);
    if input.is_empty() {
        return Vec::new();
    }
    let matches = |n: &str| n.starts_with(&input) || n.trim_start_matches(|c: char| c.is_ascii_digit()).starts_with(&input);
    // A BTreeSet keeps each book once, in order.
    let books: BTreeSet<u8> = NAMES.iter().filter(|(n, _)| matches(n)).map(|(_, book)| *book).collect();
    books.into_iter().collect()
}

/// Language codes of a Bible file, in the order names() returns the languages.
pub const LANGUAGES: [&str; 4] = ["en", "tw-asante", "fat", "tw-akuapem"];

/// The book's name in English, Asante Twi, Fante and Akuapem Twi.
pub fn names(book: u8) -> [&'static str; 4] {
    let row = book as usize; // row 0 of each file is the heading
    let local = |file: &'static str| file.lines().nth(row).and_then(|line| line.split(',').nth(1)).unwrap_or(BOOKS[row - 1]);
    [BOOKS[row - 1], local(NAME_FILES[0]), local(NAME_FILES[1]), local(NAME_FILES[2])]
}

/// One reference per comma-separated part: "John 3:16,18" -> [John 3:16, John 3:18].
pub fn parse(input: &str) -> Option<Vec<Reference>> {
    // The trailing words made only of digits, ':', '-' and ',' are the numbers; the rest is the book.
    let words: Vec<&str> = input.split_whitespace().collect();
    let is_number = |w: &str| w.chars().all(|c| c.is_ascii_digit() || ":-,".contains(c));
    let book_words = words.len() - words.iter().rev().take_while(|w| is_number(w)).count();
    let book = find_book(&words[..book_words].join(" "))?;

    // "3 16 - 18, 20" -> "3:16-18,20": glue around - : and , then a remaining space separates chapter and verse.
    let numbers = words[book_words..].join(" ")
        .replace(" -", "-").replace("- ", "-").replace(" :", ":").replace(": ", ":")
        .replace(" ,", ",").replace(", ", ",")
        .replacen(' ', ":", 1);

    let mut refs = Vec::new();
    let mut chapter = None; // the chapter later list parts like ",18" belong to
    for part in numbers.split(',') {
        let r = parse_part(book, part, chapter)?;
        if r.verse.is_none() && numbers.contains(',') {
            return None; // chapter lists ("John 3,4") aren't supported
        }
        chapter = Some(r.end.map_or(r.chapter, |(c, _)| c));
        refs.push(r);
    }
    Some(refs)
}

/// For somebody typing in a hurry: "john3:16", "Romans 8 vs 28", "psalm 23 verse 1 to 3", "jhon 3 16", "pslam 23".
/// Only for what the operator types and then sees; a spelling mistake in notes must not become a verse.
pub fn parse_loosely(input: &str) -> Option<Vec<Reference>> {
    // Letters and numbers apart: "john3:16" -> "john 3:16". The number in front of "1john" stays.
    let mut spaced = String::new();
    let mut before = ' ';
    for c in input.chars() {
        if c.is_ascii_digit() && before.is_alphabetic() {
            spaced.push(' ');
        }
        spaced.push(if c == '.' && before.is_ascii_digit() { ':' } else if c == '–' { '-' } else { c });
        before = c;
    }
    // "chapter 8 verse 28 to 30" -> "8 28 - 30"
    let words: Vec<&str> = spaced.split_whitespace().filter_map(|w| match w.trim_end_matches('.').to_lowercase().as_str() {
        "chapter" | "chap" | "ch" | "verse" | "verses" | "vs" | "v" | "vv" | "ti" | "nkyekyemu" => None,
        "to" | "through" => Some("-"),
        _ => Some(w),
    }).collect();
    if let Some(refs) = parse(&words.join(" ")) {
        return Some(refs);
    }
    // The name is misspelt: the nearest one, when there are numbers after it.
    let numbers = words.iter().rposition(|w| w.chars().any(char::is_alphabetic))? + 1;
    if numbers == words.len() {
        return None;
    }
    let book = nearest_book(&words[..numbers].join(" "))?;
    parse(&format!("{} {}", BOOKS[book as usize - 1], words[numbers..].join(" ")))
}

/// The book whose name is spelt nearly like this: "mathew", "pslams", "filipians".
pub fn nearest_book(name: &str) -> Option<u8> {
    let by_sound = |n: &str| n.replace("ph", "f"); // written as it is heard, "f" is no mistake
    let name = by_sound(&normalize(name));
    let length = name.chars().count();
    let allowed = if length < 6 { 1 } else { 2 };
    // Also against the start of the name, for "pslam" and "corinth". Whole names win, because min_by_key takes the first of equals.
    let starts = |n: &str| n.chars().take(length).collect::<String>();
    let near = |n: &str| if length < 4 { distance(&name, n) } else { distance(&name, n).min(distance(&name, &starts(n))) };
    let (book, _) = NAMES.iter().map(|(n, book)| (book, near(&by_sound(n)))).filter(|(_, d)| *d <= allowed).min_by_key(|(_, d)| *d)?;
    Some(*book)
}

/// How many letters are wrong, missing, too many or have changed places.
pub fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    // d[i][j] = the distance between the first i letters of a and the first j of b
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut best = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]));
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    best = best.min(d[i - 2][j - 2] + 1);
                }
                best
            };
        }
    }
    d[a.len()][b.len()]
}

/// "13", "3:16", "3:16-18", "3:16-4:2", or (after a comma, with `chapter` known) "18" or "18-20".
fn parse_part(book: u8, part: &str, chapter: Option<u32>) -> Option<Reference> {
    let (start, end) = match part.split_once('-') {
        Some((s, e)) => (s, Some(e)),
        None => (part, None),
    };
    let (chapter, verse) = match (start.split_once(':'), chapter) {
        (Some((c, v)), _) => (c.parse().ok()?, Some(v.parse().ok()?)),
        (None, Some(c)) => (c, Some(start.parse().ok()?)), // list part: a verse in the current chapter
        (None, None) => (start.parse().ok()?, None),        // first part without ':' is a whole chapter
    };
    let end = match (verse, end) {
        (_, None) => None,
        (None, Some(_)) => return None, // chapter ranges ("John 3-4") aren't supported
        (Some(v), Some(e)) => {
            let end = match e.split_once(':') {
                Some((c, v)) => (c.parse().ok()?, v.parse().ok()?), // "3:16-4:2"
                None => (chapter, e.parse().ok()?),                 // "3:16-18"
            };
            if end < (chapter, v) {
                return None;
            }
            Some(end)
        }
    };
    Some(Reference { book, chapter, verse, end })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(book: u8, chapter: u32, verse: Option<u32>, end: Option<(u32, u32)>) -> Reference {
        Reference { book, chapter, verse, end }
    }
    fn r(book: u8, chapter: u32, verse: Option<u32>, end: Option<(u32, u32)>) -> Option<Vec<Reference>> {
        Some(vec![one(book, chapter, verse, end)])
    }

    #[test]
    fn parses_the_required_forms() {
        assert_eq!(parse("John 3:16"), r(43, 3, Some(16), None));
        assert_eq!(parse("Jn 3:16-18"), r(43, 3, Some(16), Some((3, 18))));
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
    fn space_instead_of_colon() {
        assert_eq!(parse("john 3 16"), r(43, 3, Some(16), None));
        assert_eq!(parse("1 cor 13 4 - 7"), r(46, 13, Some(4), Some((13, 7))));
        assert_eq!(parse("John 3:16 - 18"), r(43, 3, Some(16), Some((3, 18))));
    }

    #[test]
    fn cross_chapter_ranges() {
        assert_eq!(parse("John 3:16-4:2"), r(43, 3, Some(16), Some((4, 2))));
        assert_eq!(parse("John 4:2-3:16"), None);
    }

    #[test]
    fn twi_names() {
        assert_eq!(parse("Asomafoo 2:1"), r(44, 2, Some(1), None));
        assert_eq!(parse("Asomafoɔ 2:1"), r(44, 2, Some(1), None));
        assert_eq!(parse("Nnwom Mu Dwom 1:1"), r(22, 1, Some(1), None));
        assert_eq!(parse("Nnwom 23"), r(19, 23, None, None));
        assert_eq!(parse("3 Yohane 1:4"), r(64, 1, Some(4), None));
        assert_eq!(parse("1 Mose 1:1"), r(1, 1, Some(1), None));
        assert_eq!(parse("Mmebusem 3:5"), r(20, 3, Some(5), None));
        assert_eq!(parse("ƐSRA 1:1"), r(15, 1, Some(1), None));
        assert_eq!(parse("Mose 1:1"), None); // ambiguous: which of the five?
    }

    #[test]
    fn verse_lists() {
        assert_eq!(parse("John 3:16,18"), Some(vec![one(43, 3, Some(16), None), one(43, 3, Some(18), None)]));
        assert_eq!(parse("John 3:16-18, 20"), Some(vec![one(43, 3, Some(16), Some((3, 18))), one(43, 3, Some(20), None)]));
        assert_eq!(parse("john 3 16, 4:2-3"), Some(vec![one(43, 3, Some(16), None), one(43, 4, Some(2), Some((4, 3)))]));
        assert_eq!(parse("John 3:16-4:2,5"), Some(vec![one(43, 3, Some(16), Some((4, 2))), one(43, 4, Some(5), None)]));
        assert_eq!(parse("John 3,4"), None);
        assert_eq!(parse("John 3:16,"), None);
        assert_eq!(parse("John 3:16,x"), None);
    }

    #[test]
    fn fante_names() {
        assert_eq!(parse("Ndwuma 2:1"), r(44, 2, Some(1), None));
        assert_eq!(parse("Ndwom mu Ndwom 1:1"), r(22, 1, Some(1), None));
        assert_eq!(parse("Ndwom 23"), r(19, 23, None, None));
        assert_eq!(parse("Nyikyerɛ 22:21"), r(66, 22, Some(21), None));
        assert_eq!(parse("Nyikyere 22:21"), r(66, 22, Some(21), None));
    }

    #[test]
    fn name_tables_match_english_order() {
        for file in NAME_FILES {
            let rows: Vec<&str> = file.lines().skip(1).collect();
            assert_eq!(rows.len(), 66);
            for (i, row) in rows.iter().enumerate() {
                assert_eq!(row.split(',').next(), Some(BOOKS[i]), "row {}", i + 2);
            }
        }
        // Across all the languages, no name may point to two books, or exact matching would be wrong.
        for (name, book) in NAMES.iter() {
            assert!(NAMES.iter().all(|(n, b)| n != name || b == book), "{name} names two books");
        }
    }

    #[test]
    fn finds_books_while_typing() {
        assert_eq!(matching_books("joh"), [43, 62, 63, 64]);
        assert_eq!(matching_books("Yoh"), [43, 62, 63, 64]);
        assert_eq!(matching_books("1 co"), [46]);
        assert_eq!(matching_books("nyikyere"), [66]);
        assert!(matching_books("loved").is_empty());
        assert!(matching_books(" ").is_empty());
    }

    #[test]
    fn names_in_every_language() {
        assert_eq!(names(1), ["Genesis", "1 Mose", "Gyenesis", "1 Mose"]);
        assert_eq!(names(44), ["Acts", "Asomafoɔ", "Ndwuma", "Asomafo"]);
        assert_eq!(names(66), ["Revelation", "Adiyisɛm", "Nyikyerɛ", "Adiyisɛm"]);
    }

    #[test]
    fn a_reference_typed_in_a_hurry_is_understood() {
        let romans = Some(vec![one(45, 8, Some(28), None)]);
        for s in ["romans8:28", "Romans 8 vs 28", "romans chapter 8 verse 28", "Rom. 8.28", "romams 8:28", "Rmoans 8 28", "romans 8 v. 28"] {
            assert_eq!(parse_loosely(s), romans, "{s}");
        }
        assert_eq!(parse_loosely("jhon 3:16"), Some(vec![one(43, 3, Some(16), None)]));
        assert_eq!(parse_loosely("1john 4 8"), Some(vec![one(62, 4, Some(8), None)]));
        assert_eq!(parse_loosely("1 jhon 4:8"), Some(vec![one(62, 4, Some(8), None)]));
        for (typed, book) in [("filipians", 50), ("fillipians", 50), ("phillipians", 50), ("philipians", 50), ("filipian", 50), ("efesians", 49),
                              ("ephesian", 49), ("filemon", 57), ("zefaniah", 36), ("zephania", 36), ("mathew", 40), ("revalation", 66),
                              ("jenesis", 1), ("izaiah", 23), ("galations", 48), ("collosians", 51), ("thesalonians", 52)] {
            let typed = if book == 52 { format!("1 {typed}") } else { typed.to_string() };
            assert_eq!(parse_loosely(&format!("{typed} 1 3")), Some(vec![one(book, 1, Some(3), None)]), "{typed}");
        }
        assert_eq!(parse_loosely("pslam 23"), Some(vec![one(19, 23, None, None)]));
        assert_eq!(parse_loosely("psalm 23 verse 1 to 3"), Some(vec![one(19, 23, Some(1), Some((23, 3)))]));
        for s in ["love is patient", "god so loved", "shepherd", "table 5", "3:16", ""] {
            assert_eq!(parse_loosely(s), None, "{s}");
        }
        assert_eq!(nearest_book("mathew"), Some(40));
        assert_eq!(nearest_book("xylophone"), None);
        assert_eq!(parse("jhon 3:16"), None, "notes stay strict");
    }

    #[test]
    fn rejects_non_references() {
        assert_eq!(parse("Jesus wept"), None);
        assert_eq!(parse("love 3"), None);
        assert_eq!(parse("John"), None);
        assert_eq!(parse("John 3:18-16"), None);
        assert_eq!(parse("John 3-4"), None);
        assert_eq!(parse("John x:1"), None);
        assert_eq!(parse("John 3 16 18"), None);
        assert_eq!(parse("3 16"), None);
        assert_eq!(parse(""), None);
    }
}
