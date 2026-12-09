//! # Exercise 2: Parse a Quoted String with Escapes
//!
//! Implement `parse_quoted(input: &str) -> Result<String, String>`:
//! - Require `input` to start with `'"'`.
//! - Scan left-to-right in a single pass, decoding `\"` -> `'"'`, `\\` -> `'\\'`,
//!   `\n` -> `'\n'`, and `\t` -> `'\t'`.
//! - Return an error on any other escape sequence (such as `\q`), on an
//!   unclosed quote, or on any non-whitespace characters after the closing `'"'`
//!   unless they begin with `'#'` or `';'`.

pub fn parse_quoted(input: &str) -> Result<String, String> {
    let _ = input;
    todo!()
}
