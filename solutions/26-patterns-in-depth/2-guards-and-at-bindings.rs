//! # Exercise 2: Match Guards and `@` Bindings
//!
//! Implement two functions:
//! - `classify_status(code: u16) -> String`: use `@` bindings with ranges to
//!   return `format!("ok ({c})")` for `200..=299`, `format!("client ({c})")`
//!   for `400..=499`, `format!("server ({c})")` for `500..=599`, and
//!   `format!("other ({other})")` for any other code.
//! - `evaluate_reading(reading: Option<i32>, limit: i32) -> String`:
//!   use match guards to return `"above limit"` if `Some(v)` with `v > limit`,
//!   `"negative"` if `Some(v)` with `v < 0`, `"within range"` for any other
//!   `Some(_)`, and `"no reading"` for `None`.

pub fn classify_status(code: u16) -> String {
    match code {
        c @ 200..=299 => format!("ok ({c})"),
        c @ 400..=499 => format!("client ({c})"),
        c @ 500..=599 => format!("server ({c})"),
        other => format!("other ({other})"),
    }
}

pub fn evaluate_reading(reading: Option<i32>, limit: i32) -> String {
    let label = match reading {
        Some(v) if v > limit => "above limit",
        Some(v) if v < 0 => "negative",
        Some(_) => "within range",
        None => "no reading",
    };
    String::from(label)
}
