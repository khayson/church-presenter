//! Passages people know by a name or in other words than the Bible in use: "fruit of the spirit", "love is patient".

use crate::reference::plain_letters;
use serde::Serialize;

/// One line per passage: its name, the reference, and other words people use for it, with | between them.
const TOPICS: &str = include_str!("topics.csv");

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Topic {
    pub name: &'static str,
    pub reference: &'static str,
}

fn all() -> impl Iterator<Item = (Topic, &'static str)> {
    // The names hold no commas, so splitting is enough; the first line is the heading.
    TOPICS.lines().skip(1).filter_map(|line| {
        let mut parts = line.splitn(3, ',');
        Some((Topic { name: parts.next()?, reference: parts.next()? }, parts.next()?))
    })
}

/// Letters and single spaces only, so apostrophes and commas don't matter.
fn plain(text: &str) -> String {
    let letters: String = plain_letters(text).to_lowercase().chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect();
    letters.split_whitespace().filter(|w| *w != "the").collect::<Vec<_>>().join(" ")
}

/// The passages whose name, or another way to say it, begins with these words, or is in them. The best first, at most three.
pub fn find(query: &str) -> Vec<Topic> {
    let query = plain(query);
    if query.chars().count() < 4 {
        return Vec::new();
    }
    let mut found: Vec<(u8, Topic)> = Vec::new();
    for (topic, others) in all() {
        let best = std::iter::once(topic.name).chain(others.split('|')).map(plain).filter(|n| !n.is_empty()).filter_map(|name| {
            if name == query {
                Some(0)
            } else if name.starts_with(&query) {
                Some(1)
            } else if name.contains(' ') && query.contains(&name) {
                Some(2) // "read us love is patient please"
            } else {
                None
            }
        }).min();
        if let Some(rank) = best {
            found.push((rank, topic));
        }
    }
    found.sort_by_key(|(rank, _)| *rank); // keeps the order of the file for the same rank
    found.into_iter().map(|(_, topic)| topic).take(3).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::parse;

    #[test]
    fn every_line_is_complete_and_its_reference_is_real() {
        let topics: Vec<_> = all().collect();
        assert_eq!(topics.len(), TOPICS.lines().count() - 1);
        for (t, _) in topics {
            assert!(parse(t.reference).is_some_and(|r| r[0].verse.is_some()), "{} {}", t.name, t.reference);
        }
    }

    #[test]
    fn finds_passages_by_name_and_by_other_words() {
        let first = |q: &str| find(q).first().map(|t| t.reference);
        assert_eq!(first("love is patient"), Some("1 Corinthians 13:4-8"));
        assert_eq!(first("Fruit of the Spi"), Some("Galatians 5:22-23"));
        assert_eq!(first("the lord's prayer"), Some("Matthew 6:9-13"));
        assert_eq!(first("noahs ark"), Some("Genesis 6:13-22"));
        assert_eq!(first("love"), Some("1 Corinthians 13:4-8"));
        assert_eq!(first("abc"), None);
        assert_eq!(first("nothing like this at all"), None);
    }
}
