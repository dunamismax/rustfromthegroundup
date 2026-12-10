//! # Exercise 3: Parse a Panic Location Header
//!
//! Implement `parse_panic_location(line: &str) -> Option<(&str, u32, u32)>`
//! that parses a Rust panic header line such as
//! `"thread 'main' panicked at src/main.rs:42:9:"` and returns
//! `Some(("src/main.rs", 42, 9))`. Return `None` if the line does not contain
//! `"panicked at "` followed by `file:line:col` with valid `u32` numbers.

#[must_use]
pub fn parse_panic_location(_line: &str) -> Option<(&str, u32, u32)> {
    todo!("extract (file, line, col) from a Rust panic header line")
}
