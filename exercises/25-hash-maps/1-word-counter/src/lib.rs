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
    let _ = text;
    todo!()
}

pub fn lookup_count(counts: &HashMap<String, usize>, word: &str) -> usize {
    let _ = (counts, word);
    todo!()
}
