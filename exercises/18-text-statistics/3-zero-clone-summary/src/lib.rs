//! # Exercise 3: Case-Insensitive Word Match and Lifetime Selection Without Cloning
//!
//! Implement two borrow-only helpers with zero `.clone()` calls:
//! - `count_matching_words(text: &str, target: &str) -> usize`: count how many
//!   whitespace-separated words in `text` (after stripping leading and
//!   trailing non-alphanumeric punctuation) match `target` using
//!   `eq_ignore_ascii_case`.
//! - `longer_trimmed<'a>(a: &'a str, b: &'a str) -> &'a str`: trim both `a`
//!   and `b`, and return whichever trimmed slice has more bytes (returning the
//!   trimmed `a` on a tie).

pub fn count_matching_words(text: &str, target: &str) -> usize {
    let _ = text;
    let _ = target;
    todo!()
}

pub fn longer_trimmed<'a>(a: &'a str, b: &'a str) -> &'a str {
    let _ = a;
    let _ = b;
    todo!()
}
