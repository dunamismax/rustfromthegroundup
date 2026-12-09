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

fn trim_punctuation(word: &str) -> &str {
    let mut start = word.len();
    let mut end = 0;

    for (byte_index, ch) in word.char_indices() {
        if ch.is_alphanumeric() {
            if start == word.len() {
                start = byte_index;
            }
            end = byte_index + ch.len_utf8();
        }
    }

    if start < end { &word[start..end] } else { "" }
}

pub fn count_matching_words(text: &str, target: &str) -> usize {
    let mut matches: usize = 0;
    for raw in text.split_whitespace() {
        if trim_punctuation(raw).eq_ignore_ascii_case(target) {
            matches += 1;
        }
    }
    matches
}

pub fn longer_trimmed<'a>(a: &'a str, b: &'a str) -> &'a str {
    let left = a.trim();
    let right = b.trim();
    if right.len() > left.len() {
        right
    } else {
        left
    }
}
