//! # Exercise 1: Lines and Longest Word Using Slices Only
//!
//! Implement two read-only analysis functions that allocate nothing:
//! - `count_lines(text: &str) -> usize`: count the number of lines in `text`
//!   (`0` if `text` is empty).
//! - `longest_word(text: &str) -> &str`: split `text` on whitespace, strip
//!   leading and trailing non-alphanumeric punctuation from each word, and
//!   return the longest resulting `&str` slice (by character count, keeping
//!   the first word on a tie, or `""` if there are no alphanumeric words).

pub fn count_lines(text: &str) -> usize {
    let _ = text;
    todo!()
}

pub fn longest_word(text: &str) -> &str {
    let _ = text;
    todo!()
}
