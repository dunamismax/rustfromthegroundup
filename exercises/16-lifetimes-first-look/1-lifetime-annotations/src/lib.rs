//! # Exercise 1: Connect Input and Output References With `'a`
//!
//! Implement two functions using explicit lifetime annotations `<'a>`:
//! - `longer<'a>(a: &'a str, b: &'a str) -> &'a str`: return whichever slice
//!   has more bytes (`a` on a tie).
//! - `pick_non_empty<'a>(primary: &'a str, fallback: &'a str) -> &'a str`:
//!   trim `primary`; if the trimmed slice is not empty, return it; otherwise
//!   return `fallback`.

pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    let _ = a;
    let _ = b;
    todo!()
}

pub fn pick_non_empty<'a>(primary: &'a str, fallback: &'a str) -> &'a str {
    let _ = primary;
    let _ = fallback;
    todo!()
}
