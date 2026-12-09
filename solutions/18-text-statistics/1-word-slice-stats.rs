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
    let mut lines: usize = 0;
    for _line in text.lines() {
        lines += 1;
    }
    lines
}

fn count_chars(text: &str) -> usize {
    let mut chars: usize = 0;
    for _ch in text.chars() {
        chars += 1;
    }
    chars
}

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

pub fn longest_word(text: &str) -> &str {
    let mut best = "";
    let mut best_len: usize = 0;

    for raw in text.split_whitespace() {
        let cleaned = trim_punctuation(raw);
        let len = count_chars(cleaned);
        if len > best_len {
            best = cleaned;
            best_len = len;
        }
    }

    best
}
