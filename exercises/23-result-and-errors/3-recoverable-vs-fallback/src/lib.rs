//! # Exercise 3: Validating Ranges and Falling Back Safely
//!
//! Implement two functions:
//! - `parse_percentage(text: &str) -> Result<u8, String>`: trim `text`, parse
//!   it as `u8`, and return `Err` if parsing fails or if the value is greater
//!   than `100`.
//! - `percentage_or_default(text: &str, default: u8) -> u8`: call
//!   `parse_percentage(text)` and return `default` whenever it returns `Err`.

pub fn parse_percentage(text: &str) -> Result<u8, String> {
    let _ = text;
    todo!()
}

pub fn percentage_or_default(text: &str, default: u8) -> u8 {
    let _ = (text, default);
    todo!()
}
