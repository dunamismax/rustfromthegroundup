//! # Exercise 2: Independent Lifetimes and `'static`
//!
//! Implement three lifetime-annotated functions:
//! - `first_only<'a>(primary: &'a str, _secondary: &str) -> &'a str`:
//!   return `primary` without tying its lifetime to `_secondary`.
//! - `default_status() -> &'static str`: return the static string literal
//!   `"ready"`.
//! - `non_empty_or<'a>(candidate: &'a str, fallback: &'a str) -> &'a str`:
//!   return `candidate.trim()` if it is non-empty, otherwise return `fallback`.

pub fn first_only<'a>(primary: &'a str, _secondary: &str) -> &'a str {
    primary
}

pub fn default_status() -> &'static str {
    "ready"
}

pub fn non_empty_or<'a>(candidate: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}
