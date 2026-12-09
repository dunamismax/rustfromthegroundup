//! # Exercise 3: Validating Ranges and Falling Back Safely
//!
//! Implement two functions:
//! - `parse_percentage(text: &str) -> Result<u8, String>`: trim `text`, parse
//!   it as `u8`, and return `Err` if parsing fails or if the value is greater
//!   than `100`.
//! - `percentage_or_default(text: &str, default: u8) -> u8`: call
//!   `parse_percentage(text)` and return `default` whenever it returns `Err`.

pub fn parse_percentage(text: &str) -> Result<u8, String> {
    let trimmed = text.trim();
    let value = match trimmed.parse::<u8>() {
        Ok(n) => n,
        Err(_) => return Err(format!("invalid percentage: '{trimmed}'")),
    };
    if value > 100 {
        return Err(format!("percentage out of range (0..=100): {value}"));
    }
    Ok(value)
}

pub fn percentage_or_default(text: &str, default: u8) -> u8 {
    // `.unwrap_or(default)` extracts `Ok(v)` or returns `default` without panicking.
    parse_percentage(text).unwrap_or(default)
}
