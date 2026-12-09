//! # Exercise 1: Take and Return Ownership
//!
//! Implement two functions that move `String` ownership in and back out:
//! - `add_suffix(mut text: String, suffix: &str) -> String`: append `suffix`
//!   onto `text` and return ownership of `text`.
//! - `char_count_and_return(text: String) -> (String, usize)`: compute
//!   `text.chars().count()` and return `(text, count)` so the caller keeps
//!   ownership of the `String`.

pub fn add_suffix(mut text: String, suffix: &str) -> String {
    let _ = &mut text;
    let _ = suffix;
    todo!()
}

pub fn char_count_and_return(text: String) -> (String, usize) {
    let _ = text;
    todo!()
}
