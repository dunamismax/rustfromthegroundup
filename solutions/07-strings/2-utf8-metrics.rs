//! # Exercise 2: Bytes vs Characters
//!
//! Implement two functions:
//! - `extra_utf8_bytes(text: &str) -> usize`: return how many more UTF-8 bytes
//!   `text` uses than Unicode characters (`text.len() - text.chars().count()`).
//! - `count_vowels(text: &str) -> usize`: walk `text.chars()` and count how
//!   many characters are ASCII vowels (`'a'`, `'e'`, `'i'`, `'o'`, `'u'`,
//!   lowercase or uppercase).

pub fn extra_utf8_bytes(text: &str) -> usize {
    // Every UTF-8 character takes 1..=4 bytes, so `len()` is always >= `chars().count()`.
    text.len() - text.chars().count()
}

pub fn count_vowels(text: &str) -> usize {
    let mut total: usize = 0;
    for ch in text.chars() {
        let is_vowel = ch == 'a'
            || ch == 'e'
            || ch == 'i'
            || ch == 'o'
            || ch == 'u'
            || ch == 'A'
            || ch == 'E'
            || ch == 'I'
            || ch == 'O'
            || ch == 'U';
        if is_vowel {
            total += 1;
        }
    }
    total
}
