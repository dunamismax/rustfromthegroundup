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
    let trimmed = raw.trim_end_matches(['\r', '\n']).trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(rest) = trimmed.strip_prefix("/nick") {
        return Some(Command::Nick(rest.trim().to_string()));
    }
    if trimmed == "/who" {
        return Some(Command::Who);
    }
    if trimmed == "/quit" {
        return Some(Command::Quit);
    }
    Some(Command::Say(trimmed.to_string()))
}

pub fn validate_nick(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("nickname cannot be empty".to_string());
    }
    if name.len() > 20 {
        return Err("nickname must be at most 20 characters".to_string());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("nickname contains invalid characters".to_string());
    }
    Ok(name.to_string())
}
