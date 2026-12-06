//! # Exercise 1: Parse or Fall Back to a Default
//!
//! Implement `parse_or_default`: trim whitespace from `text`, attempt to parse
//! it as an `i32`, and use `match` to return the parsed integer on `Ok(n)` or
//! `default` on `Err(_)`.

pub fn parse_or_default(text: &str, default: i32) -> i32 {
    // `.trim()` removes surrounding spaces and both `\n` and `\r\n` endings.
    match text.trim().parse::<i32>() {
        Ok(number) => number,
        Err(_) => default,
    }
}
