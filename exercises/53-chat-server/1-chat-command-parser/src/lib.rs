//! # Exercise 1: Chat Command Parser and Nickname Validator
//!
//! Implement `parse_line(raw: &str) -> Option<Command>` and
//! `validate_nick(raw: &str) -> Result<String, String>`:
//! - `parse_line` trims `\r`, `\n`, and outer whitespace, returns `None` on
//!   blank lines, parses `"/nick <rest>"` into `Command::Nick(rest.trim().to_string())`,
//!   `"/who"` into `Command::Who`, `"/quit"` into `Command::Quit`, and anything
//!   else into `Command::Say(trimmed.to_string())`.
//! - `validate_nick` trims `raw` and accepts only 1..=20 ASCII letters, digits,
//!   `'_'`, or `'-'`, returning `Err(...)` otherwise.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Nick(String),
    Who,
    Quit,
    Say(String),
}

#[must_use]
pub fn parse_line(raw: &str) -> Option<Command> {
    let _ = raw;
    todo!()
}

pub fn validate_nick(raw: &str) -> Result<String, String> {
    let _ = raw;
    todo!()
}
