//! # Exercise 1: Highlight Non-Overlapping Matches
//!
//! Implement `highlight_ascii(line: &str, query: &str, ignore_case: bool, use_color: bool) -> Option<String>`:
//! - Return `None` if `query` is empty or does not appear in `line`.
//! - When `use_color` is `false`, return `Some(line.to_string())` unchanged if
//!   at least one match exists.
//! - When `use_color` is `true`, wrap every non-overlapping match in
//!   `"\x1b[1;31m"` and `"\x1b[0m"`, preserving the original capitalization of
//!   `line` even when `ignore_case` is `true`.

pub const RED: &str = "\x1b[1;31m";
pub const RESET: &str = "\x1b[0m";

pub fn highlight_ascii(
    line: &str,
    query: &str,
    ignore_case: bool,
    use_color: bool,
) -> Option<String> {
    let _ = (line, query, ignore_case, use_color);
    todo!()
}
