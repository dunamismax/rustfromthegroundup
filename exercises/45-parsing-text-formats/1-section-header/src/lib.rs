//! # Exercise 1: Parse an INI Section Header
//!
//! Implement `parse_section_header(line: &str) -> Result<String, String>`:
//! - Trim leading and trailing whitespace from `line`.
//! - Require the line to begin with `'['` and contain a closing `']'`.
//! - Extract and trim the section name between `'['` and `']'`; reject empty
//!   names or names containing characters other than ASCII letters, digits,
//!   `'_'`, `'-'`, or `'.'`.
//! - Allow trailing whitespace or a `#`/`;` comment after `']'`, but reject
//!   any other trailing text.

pub fn parse_section_header(line: &str) -> Result<String, String> {
    let _ = line;
    todo!()
}
