//! # Exercise 3: Reducing Sequences With `fold`
//!
//! Implement two functions using `.fold(...)`:
//! - `digits_to_number(digits: &[u32]) -> u32`: combine base-10 digits (such
//!   as `&[4, 2, 7]`) into a single `u32` (`427`), returning `0` for an empty
//!   slice.
//! - `longest_word_len(text: &str) -> usize`: split `text` on whitespace
//!   (`split_whitespace`) and return the byte length of the longest word, or
//!   `0` if `text` has no words.

pub fn digits_to_number(digits: &[u32]) -> u32 {
    digits.iter().fold(0, |acc, &d| acc * 10 + d)
}

pub fn longest_word_len(text: &str) -> usize {
    text.split_whitespace()
        .map(str::len)
        .fold(0, |best, len| if len > best { len } else { best })
}
