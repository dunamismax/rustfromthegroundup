//! # Exercise 1: Word Counter With the Entry API
//!
//! Implement two functions:
//! - `count_words(text: &str) -> HashMap<String, usize>`: split `text` on
//!   whitespace, lowercase each word with `to_ascii_lowercase()`, and count
//!   occurrences using `.entry(...).or_insert(0)`.
//! - `lookup_count(counts: &HashMap<String, usize>, word: &str) -> usize`:
//!   return the stored count for `word.to_ascii_lowercase()`, or `0` if absent.

use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw.to_ascii_lowercase();
        let entry = counts.entry(word).or_insert(0);
        *entry += 1;
    }
    counts
}

pub fn lookup_count(counts: &HashMap<String, usize>, word: &str) -> usize {
    let key = word.to_ascii_lowercase();
    counts.get(&key).copied().unwrap_or(0)
}
