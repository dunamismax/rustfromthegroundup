//! # Exercise 1: Return String Slices Without Allocating
//!
//! Implement two functions that return `&str` slices into their input:
//! - `first_word(text: &str) -> &str`: return the slice before the first ASCII
//!   space (`' '`), or all of `text` if there is no space.
//! - `after_colon(line: &str) -> &str`: find the first `:` byte and return the
//!   trimmed slice after it (`trim()`); if there is no `:`, return `""`.

pub fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        // ASCII space is 1 byte (0x20), so `index` is guaranteed to sit on a
        // valid UTF-8 character boundary.
        if bytes[index] == b' ' {
            return &text[..index];
        }
        index += 1;
    }
    text
}

pub fn after_colon(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b':' {
            // Skip the 1-byte ':' itself and trim any surrounding whitespace.
            return line[index + 1..].trim();
        }
        index += 1;
    }
    ""
}
