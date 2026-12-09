//! # Exercise 1: Borrow Text Without Moving It
//!
//! Implement two read-only functions that accept `&str` borrows:
//! - `count_words(text: &str) -> usize`: count how many whitespace-separated
//!   words appear in `text` (consecutive spaces or tabs count as one gap).
//! - `longer_byte_len(a: &str, b: &str) -> usize`: return the larger of
//!   `a.len()` and `b.len()`.

pub fn count_words(text: &str) -> usize {
    let _ = text;
    todo!()
}

pub fn longer_byte_len(a: &str, b: &str) -> usize {
    let _ = a;
    let _ = b;
    todo!()
}
