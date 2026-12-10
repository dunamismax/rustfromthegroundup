//! # Exercise 3: Panic-Free Key-Value Line Parser
//!
//! Implement `parse_kv_line(line: &str) -> Option<(&str, &str)>` that splits
//! `line` on the first `'='`, trims whitespace from both sides, and returns
//! `Some((key, value))` only when `key` is non-empty and contains no
//! whitespace. It must never panic on any arbitrary Unicode input.

#[must_use]
pub fn parse_kv_line(_line: &str) -> Option<(&str, &str)> {
    todo!("split on first '=', trim both sides, and reject empty or whitespace-containing keys")
}
