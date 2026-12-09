//! # Exercise 1: Parse an INI Section Header
//!
//! Implement `parse_section_header(line: &str) -> Result<String, String>`:
//! - Trim leading and trailing whitespace from `line`.
//! - Require the line to begin with `'['` and contain a closing `']'`.
//! - Extract and trim the section name between `'['` and `']'`; reject empty
//!   names or names containing characters other than ASCII letters, digits,
//!   `'_'`, `'-'`, or `'.'`.
//! - Allow trailing whitespace or a `#`/`;` comment after `']'`, but reject
//!   any other trailing text.

pub fn parse_section_header(line: &str) -> Result<String, String> {
    let trimmed = line.trim();
    let Some(after_open) = trimmed.strip_prefix('[') else {
        return Err(String::from("section header must start with '['"));
    };
    let Some((raw_name, after_close)) = after_open.split_once(']') else {
        return Err(String::from("unclosed section header: expected ']'"));
    };

    let name = raw_name.trim();
    if name.is_empty() {
        return Err(String::from("section name cannot be empty"));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    {
        return Err(format!("invalid section name '{name}'"));
    }

    let tail = after_close.trim();
    if !tail.is_empty() && !tail.starts_with('#') && !tail.starts_with(';') {
        return Err(format!("unexpected trailing text '{tail}' after ']'"));
    }

    Ok(name.to_string())
}
