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
    if query.is_empty() {
        return None;
    }

    let haystack = if ignore_case {
        line.to_ascii_lowercase()
    } else {
        line.to_string()
    };
    let needle = if ignore_case {
        query.to_ascii_lowercase()
    } else {
        query.to_string()
    };

    let mut pos = 0;
    let mut out = String::new();
    let mut found = false;

    while let Some(rel) = haystack[pos..].find(&needle) {
        found = true;
        let start = pos + rel;
        let end = start + needle.len();
        if use_color {
            out.push_str(&line[pos..start]);
            out.push_str(RED);
            out.push_str(&line[start..end]);
            out.push_str(RESET);
        }
        pos = end;
    }

    if !found {
        return None;
    }
    if use_color {
        out.push_str(&line[pos..]);
        Some(out)
    } else {
        Some(line.to_string())
    }
}
