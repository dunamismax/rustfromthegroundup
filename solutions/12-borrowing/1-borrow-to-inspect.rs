//! # Exercise 1: Borrow Text Without Moving It
//!
//! Implement two read-only functions that accept `&str` borrows:
//! - `count_words(text: &str) -> usize`: count how many whitespace-separated
//!   words appear in `text` (consecutive spaces or tabs count as one gap).
//! - `longer_byte_len(a: &str, b: &str) -> usize`: return the larger of
//!   `a.len()` and `b.len()`.

pub fn count_words(text: &str) -> usize {
    let mut words: usize = 0;
    let mut in_word = false;

    for ch in text.chars() {
        if ch.is_whitespace() {
            in_word = false;
        } else if !in_word {
            words += 1;
            in_word = true;
        }
    }

    words
}

pub fn longer_byte_len(a: &str, b: &str) -> usize {
    if a.len() >= b.len() { a.len() } else { b.len() }
}
