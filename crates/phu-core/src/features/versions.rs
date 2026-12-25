//! Compares version numbers.

use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
enum Part<'a> {
    Number(&'a str),
    Word(&'a str),
}

/// Compares two versions part by part, as the common updater Sparkle does it: numbers by their
/// value, `1.5` is newer than `1.5b3`, and zeros at the end mean nothing.
pub fn compare(a: &str, b: &str) -> Ordering {
    let (a, b) = (parts(a), parts(b));
    for index in 0..a.len().max(b.len()) {
        let order = match (a.get(index), b.get(index)) {
            (Some(Part::Number(a)), Some(Part::Number(b))) => by_value(a, b),
            (Some(Part::Word(a)), Some(Part::Word(b))) => a.cmp(b),
            (Some(Part::Number(_)), Some(Part::Word(_))) => Ordering::Greater,
            (Some(Part::Word(_)), Some(Part::Number(_))) => Ordering::Less,
            (Some(Part::Number(a)), None) => by_value(a, "0"),
            (None, Some(Part::Number(b))) => by_value("0", b),
            (Some(Part::Word(_)), None) => Ordering::Less,
            (None, Some(Part::Word(_))) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    Ordering::Equal
}

/// Tells if a version is only numbers and dots. Others from two places can mean different things.
pub fn is_plain(version: &str) -> bool {
    version
        .split('.')
        .all(|part| !part.is_empty() && part.bytes().all(|it| it.is_ascii_digit()))
}

/// Works for numbers of any length.
fn by_value(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.trim_start_matches('0'), b.trim_start_matches('0'));
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

fn parts(version: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut rest = version;
    while let Some(first) = rest.chars().next() {
        let is_digit = first.is_ascii_digit();
        let is_same = |it: char| it.is_ascii_digit() == is_digit && it.is_alphanumeric();
        let end = rest.find(|it| !is_same(it)).unwrap_or(rest.len());
        if end == 0 {
            // A dot, a space or another sign between two parts.
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let (part, after) = rest.split_at(end);
        parts.push(if is_digit {
            Part::Number(part)
        } else {
            Part::Word(part)
        });
        rest = after;
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_their_numbers() {
        use Ordering::{Equal, Greater, Less};
        for (a, b, order) in [
            ("1.10", "1.9", Greater),
            ("1.0", "1.0.0", Equal),
            ("1.0.1", "1.0", Greater),
            ("2024.1", "24.9", Greater),
            ("1.5", "1.5b3", Greater),
            ("1.5b3", "1.5b10", Less),
            ("1.5a1", "1.5b1", Less),
            ("007", "7", Equal),
            (
                "99999999999999999999999",
                "99999999999999999999998",
                Greater,
            ),
            ("1.2 (300)", "1.2 (301)", Less),
            ("", "", Equal),
            ("১.২", "১.২", Equal),
        ] {
            assert_eq!(compare(a, b), order, "{a} and {b}");
            assert_eq!(compare(b, a), order.reverse(), "{b} and {a}");
        }
    }

    #[test]
    fn only_numbers_and_dots_are_plain() {
        assert!(is_plain("1.20.3") && is_plain("7"));
        for other in ["", "1.", "1.2b", "latest", "1.2 (3)", "1,2"] {
            assert!(!is_plain(other), "{other}");
        }
    }
}
