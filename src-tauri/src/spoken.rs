//! Finds Bible references in what a preacher says: "First Corinthians chapter 13, verses 4 to 7", "John 3:16",
//! and, once a passage is open, just "verse 17". Typed references are read by reference.rs.

use crate::reference::{exact_book, Reference};
use serde::{Deserialize, Serialize};

/// Names people say that are not in the book lists.
const ALSO_CALLED: [(&str, u8); 5] =
    [("psalm", 19), ("proverb", 20), ("song of songs", 22), ("songs of solomon", 22), ("revelations", 66)];

/// Books with one chapter, where "Jude 24" means verse 24.
const ONE_CHAPTER: [u8; 5] = [31, 57, 63, 64, 65];

const SMALL: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
];
const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];

/// Where the preacher is, carried from one phrase to the next.
#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    named: Option<u8>,       // the book last mentioned, for "chapter 8"
    pub open: Option<(u8, u32)>, // the book and chapter last opened, for "verse 28"
    pub reading: Option<(u8, u32, u32)>, // the verse last named or read aloud, to follow the reading from there
}

#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    Number(u32),
    Colon, // between chapter and verse: "3:16" or "3.16"
    Dash,  // a range: "16-18"
    Stop,  // the end of a sentence
}
use Token::*;

/// Every reference in the text, in the order they were said. `place` is read and brought up to date.
pub fn references(text: &str, place: &mut Place) -> Vec<Reference> {
    let tokens = tokens(text);
    let mut found = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let rest = &tokens[i..];
        let mut used = 1;
        let mut reference = None;
        if let Some((book, length)) = book_at(rest) {
            place.named = Some(book);
            used = length;
            if let Some((r, more)) = chapter_at(book, &rest[length..]) {
                reference = Some(r);
                used += more;
            }
        } else if let (true, Some(book)) = (is(rest, 0, &["chapter"]), place.named) {
            if let Some((r, length)) = chapter_at(book, rest) {
                reference = Some(r);
                used = length;
            }
        } else if let (true, Some((book, chapter))) = (is(rest, 0, &["verse", "verses"]), place.open) {
            if let Some((verse, end, length)) = verses_at(chapter, rest) {
                reference = Some(Reference { book, chapter, verse: Some(verse), end });
                used = length;
            }
        }
        if let Some(r) = reference {
            *place = Place { named: Some(r.book), open: Some((r.book, r.chapter)), reading: Some((r.book, r.chapter, r.verse.unwrap_or(1))) };
            found.push(r);
        }
        i += used;
    }
    found
}

/// Is the token at this place one of these words?
fn is(tokens: &[Token], at: usize, words: &[&str]) -> bool {
    matches!(tokens.get(at), Some(Word(w)) if words.contains(&w.as_str()))
}

/// A book's name at the start of the tokens, and how many tokens it takes: "john", "1 john", "first john", "song of solomon".
fn book_at(tokens: &[Token]) -> Option<(u8, usize)> {
    let number = match tokens.first()? {
        Number(n @ 1..=3) => Some(*n),
        Word(w) => ["first", "second", "third"].iter().position(|o| o == w).map(|i| i as u32 + 1),
        _ => None,
    };
    let start = if number.is_some() { 1 } else { 0 };
    let words: Vec<&str> = tokens[start..].iter().take(4)
        .map_while(|t| if let Word(w) = t { Some(w.as_str()) } else { None })
        .collect();
    // The longest name first, so "song of solomon" is not cut short.
    (1..=words.len()).rev().find_map(|length| {
        let name = words[..length].join(" ");
        let book = match number {
            Some(n) => exact_book(&format!("{n} {name}")),
            None => exact_book(&name).or_else(|| ALSO_CALLED.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)),
        };
        book.map(|b| (b, start + length))
    })
}

/// "chapter 3 verse 16", "3:16-18", "3 16" or "23" after a book, and how many tokens it takes.
fn chapter_at(book: u8, tokens: &[Token]) -> Option<(Reference, usize)> {
    let mut i = if is(tokens, 0, &["chapter", "chapters"]) { 1 } else { 0 };
    let Some(Number(n)) = tokens.get(i) else { return None };
    i += 1;
    let mut chapter = *n;
    if chapter == 0 {
        return None;
    }
    if chapter > 150 {
        // No book has so many chapters: "John 316" is 3:16 written without the colon.
        return Some((Reference { book, chapter: chapter / 100, verse: Some(chapter % 100), end: None }, i))
            .filter(|(r, _)| r.chapter <= 150 && r.verse != Some(0));
    }
    if chapter > 1 && ONE_CHAPTER.contains(&book) {
        i -= 1; // that number was the verse
        chapter = 1;
    }
    match verses_at(chapter, &tokens[i..]) {
        Some((verse, end, more)) => Some((Reference { book, chapter, verse: Some(verse), end }, i + more)),
        None => Some((Reference { book, chapter, verse: None, end: None }, i)),
    }
}

type Verses = (u32, Option<(u32, u32)>, usize); // first verse, end of the range, tokens used

/// ":16", "verse 16", "and verses 16 to 18", or a bare "16".
fn verses_at(chapter: u32, tokens: &[Token]) -> Option<Verses> {
    let mut i = 0;
    while is(tokens, i, &["and", "from", "the", "at", "reading"]) {
        i += 1;
    }
    if is(tokens, i, &["verse", "verses"]) || (i == 0 && tokens.first() == Some(&Colon)) {
        i += 1;
    } else if i > 0 {
        return None; // "John 3 and 4 people": those words only count in front of "verse"
    }
    let Some(Number(verse)) = tokens.get(i) else { return None };
    let verse = *verse;
    i += 1;
    if verse == 0 {
        return None;
    }

    let mut j = i;
    let joined = is(tokens, j, &["and"]); // "verses 4 and 5"
    if tokens.get(j) == Some(&Dash) || joined || is(tokens, j, &["to", "through", "until", "till"]) {
        j += 1;
        if is(tokens, j, &["verse"]) {
            j += 1;
        }
        if let Some(Number(last)) = tokens.get(j) {
            if let (Some(Colon), Some(Number(v))) = (tokens.get(j + 1), tokens.get(j + 2)) {
                if *last > chapter && !joined {
                    return Some((verse, Some((*last, *v)), j + 3)); // "3:16-4:2"
                }
            } else if *last > verse && (!joined || *last == verse + 1) {
                return Some((verse, Some((chapter, *last)), j + 1));
            }
        }
    }
    Some((verse, None, i))
}

fn tokens(text: &str) -> Vec<Token> {
    let mut words: Vec<Token> = Vec::new();
    for raw in text.to_lowercase().split_whitespace() {
        let word = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if word.starts_with(|c: char| c.is_ascii_digit()) {
            let mut digits = String::new();
            // The space at the end makes the loop put the last number away too.
            for c in word.chars().chain([' ']) {
                if c.is_ascii_digit() {
                    digits.push(c);
                    continue;
                }
                if let Ok(n) = digits.parse() {
                    words.push(Number(n));
                }
                digits.clear();
                match c {
                    ':' | '.' => words.push(Colon),
                    '-' | '–' => words.push(Dash),
                    _ => {} // the letters of "1st", or a comma
                }
            }
        } else {
            words.extend(word.split('-').filter(|w| !w.is_empty()).map(|w| Word(w.to_string())));
        }
        if raw.ends_with(['.', '?', '!']) {
            words.push(Stop);
        }
    }

    // Second pass: number words become numbers.
    let mut tokens = Vec::new();
    let mut words = words.into_iter().peekable();
    while let Some(token) = words.next() {
        let Word(word) = &token else {
            tokens.push(token);
            continue;
        };
        let small = SMALL.iter().position(|s| s == word).map(|n| n as u32);
        let tens = TENS.iter().position(|t| t == word).map(|n| (n as u32 + 2) * 10);
        // What the last token was decides whether this one adds to it: "twenty" "three", "hundred" "nineteen".
        let is_hundred = word == "hundred";
        match (small.or(tens), is_hundred) {
            (Some(n), _) => {
                let mut n = n;
                if tens.is_some() {
                    if let Some(unit) = words.peek().and_then(unit) {
                        n += unit;
                        words.next();
                    }
                }
                tokens.push(Number(n));
            }
            (None, true) => {
                let hundreds = match tokens.last() {
                    Some(Number(n @ 1..=9)) => *n,
                    _ => 1, // "a hundred"
                };
                if matches!(tokens.last(), Some(Number(1..=9))) {
                    tokens.pop();
                }
                if matches!(words.peek(), Some(Word(w)) if w == "and") {
                    words.next();
                }
                let mut n = hundreds * 100;
                if let Some(Word(w)) = words.peek() {
                    if let Some(small) = SMALL.iter().position(|s| s == w) {
                        n += small as u32;
                        words.next();
                    } else if let Some(tens) = TENS.iter().position(|t| t == w) {
                        n += (tens as u32 + 2) * 10;
                        words.next();
                        if let Some(unit) = words.peek().and_then(unit) {
                            n += unit;
                            words.next();
                        }
                    }
                }
                tokens.push(Number(n));
            }
            _ => tokens.push(token),
        }
    }
    tokens
}

/// 1 to 9 as a word.
fn unit(token: &Token) -> Option<u32> {
    let Word(word) = token else { return None };
    SMALL[1..10].iter().position(|s| s == word).map(|n| n as u32 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is heard in the text when nothing was open before, written like "43 3:16-18".
    fn heard(text: &str) -> Vec<String> {
        heard_after(text, &mut Place::default())
    }
    fn heard_after(text: &str, place: &mut Place) -> Vec<String> {
        references(text, place).iter().map(|r| {
            let verse = r.verse.map(|v| format!(":{v}")).unwrap_or_default();
            let end = r.end.map(|(c, v)| if c == r.chapter { format!("-{v}") } else { format!("-{c}:{v}") }).unwrap_or_default();
            format!("{} {}{verse}{end}", r.book, r.chapter)
        }).collect()
    }

    #[test]
    fn written_the_way_the_speech_engine_writes() {
        assert_eq!(heard("Turn with me to John 3:16."), ["43 3:16"]);
        assert_eq!(heard("In 1 Corinthians 13:4-7, Paul says"), ["46 13:4-7"]);
        assert_eq!(heard("John 3:16-4:2"), ["43 3:16-4:2"]);
        assert_eq!(heard("John 316 says"), ["43 3:16"]);
        assert_eq!(heard("Psalm 23 and Romans 8, verse 28"), ["19 23", "45 8:28"]);
        assert_eq!(heard("Psalm 119:105"), ["19 119:105"]);
        assert_eq!(heard("Jude 24"), ["65 1:24"]);
    }

    #[test]
    fn written_out_in_words() {
        assert_eq!(heard("the book of First Corinthians chapter thirteen verses four to seven"), ["46 13:4-7"]);
        assert_eq!(heard("Second Timothy, chapter 3 and verse 16"), ["55 3:16"]);
        assert_eq!(heard("Psalm one hundred and nineteen verse one hundred and five"), ["19 119:105"]);
        assert_eq!(heard("Proverbs chapter twenty-two from verse six"), ["20 22:6"]);
        assert_eq!(heard("Isaiah forty verse thirty one"), ["23 40:31"]);
        assert_eq!(heard("Song of Songs chapter 2 verses 1 and 2"), ["22 2:1-2"]);
        assert_eq!(heard("Yohane 3:16"), ["43 3:16"]);
    }

    #[test]
    fn carries_on_from_the_open_passage() {
        let mut place = Place::default();
        assert!(heard_after("Verse 17", &mut place).is_empty()); // nothing is open yet
        assert_eq!(heard_after("Open to John chapter 3.", &mut place), ["43 3"]);
        assert_eq!(heard_after("Verse 16. And look at verse 18 to 20", &mut place), ["43 3:16", "43 3:18-20"]);
        assert_eq!(heard_after("Now chapter 4 verse 1", &mut place), ["43 4:1"]);
        // The preacher pauses after the name.
        assert!(heard_after("Let us read from Romans.", &mut place).is_empty());
        assert_eq!(heard_after("Chapter 8, verse 28.", &mut place), ["45 8:28"]);
    }

    #[test]
    fn ordinary_talk_is_not_a_reference() {
        for text in [
            "John said to them, three of you will go", "Mark my words", "Job lost everything", "God is good",
            "There were 12 of them and 3 stayed", "John. 3 people came", "chapter 5", "verse", "John 0", "",
        ] {
            assert!(heard(text).is_empty(), "{text}: {:?}", heard(text));
        }
        assert_eq!(heard("John 3 and 4 other people"), ["43 3"]);
    }
}
