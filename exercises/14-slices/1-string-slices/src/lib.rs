//! # Exercise 1: Return String Slices Without Allocating
//!
//! Implement two functions that return `&str` slices into their input:
//! - `first_word(text: &str) -> &str`: return the slice before the first ASCII
//!   space (`' '`), or all of `text` if there is no space.
//! - `after_colon(line: &str) -> &str`: find the first `:` byte and return the
//!   trimmed slice after it (`trim()`); if there is no `:`, return `""`.

pub fn first_word(text: &str) -> &str {
    let _ = text;
    todo!()
}

pub fn after_colon(line: &str) -> &str {
    let _ = line;
    todo!()
}
