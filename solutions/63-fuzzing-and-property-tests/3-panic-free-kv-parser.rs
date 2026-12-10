//! # Exercise 3: Panic-Free Key-Value Line Parser
//!
//! Implement `parse_kv_line(line: &str) -> Option<(&str, &str)>` that splits
//! `line` on the first `'='`, trims whitespace from both sides, and returns
//! `Some((key, value))` only when `key` is non-empty and contains no
//! whitespace. It must never panic on any arbitrary Unicode input.

#[must_use]
pub fn parse_kv_line(line: &str) -> Option<(&str, &str)> {
    // `split_once('=')` always splits on a valid UTF-8 boundary and keeps any
    // additional `'='` characters inside `raw_val`.
    let (raw_key, raw_val) = line.split_once('=')?;
    let key = raw_key.trim();
    if key.is_empty() || key.chars().any(char::is_whitespace) {
        return None;
    }
    Some((key, raw_val.trim()))
}
