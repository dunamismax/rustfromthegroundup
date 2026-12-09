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
    let _ = primary;
    todo!()
}

pub fn default_status() -> &'static str {
    todo!()
}

pub fn non_empty_or<'a>(candidate: &'a str, fallback: &'a str) -> &'a str {
    let _ = (candidate, fallback);
    todo!()
}
