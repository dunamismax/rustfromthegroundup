//! # Exercise 3: Fix String Indexing (`E0277`)
//!
//! This starter fails to compile with error `E0277` because Rust does not
//! allow integer indexing on `String` or `&str`. Run
//! `cargo check -p x07-3-e0277-fix-string-index`, read the compiler message,
//! and replace `word[0] == expected` with `word.starts_with(expected)`.

pub fn starts_with_char(word: &str, expected: char) -> bool {
    // `.starts_with(char)` checks the first Unicode scalar value safely without byte indexing.
    word.starts_with(expected)
}
