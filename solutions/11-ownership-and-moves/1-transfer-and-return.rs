//! # Exercise 1: Take and Return Ownership
//!
//! Implement two functions that move `String` ownership in and back out:
//! - `add_suffix(mut text: String, suffix: &str) -> String`: append `suffix`
//!   onto `text` and return ownership of `text`.
//! - `char_count_and_return(text: String) -> (String, usize)`: compute
//!   `text.chars().count()` and return `(text, count)` so the caller keeps
//!   ownership of the `String`.

pub fn add_suffix(mut text: String, suffix: &str) -> String {
    text.push_str(suffix);
    text
}

pub fn char_count_and_return(text: String) -> (String, usize) {
    // Compute the count BEFORE moving `text` into the returned tuple.
    let count = text.chars().count();
    (text, count)
}
