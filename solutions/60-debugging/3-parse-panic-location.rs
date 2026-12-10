//! # Exercise 3: Parse a Panic Location Header
//!
//! Implement `parse_panic_location(line: &str) -> Option<(&str, u32, u32)>`
//! that parses a Rust panic header line such as
//! `"thread 'main' panicked at src/main.rs:42:9:"` and returns
//! `Some(("src/main.rs", 42, 9))`. Return `None` if the line does not contain
//! `"panicked at "` followed by `file:line:col` with valid `u32` numbers.

#[must_use]
pub fn parse_panic_location(line: &str) -> Option<(&str, u32, u32)> {
    let (_, rest) = line.split_once("panicked at ")?;
    let trimmed = rest.trim().trim_end_matches(':');

    // Split from the right twice so Windows paths like `C:\proj\lib.rs:10:5`
    // keep their drive-letter colon intact.
    let (before_col, col_str) = trimmed.rsplit_once(':')?;
    let (file, line_str) = before_col.rsplit_once(':')?;
    if file.is_empty() {
        return None;
    }

    let line_num = line_str.parse::<u32>().ok()?;
    let col_num = col_str.parse::<u32>().ok()?;
    Some((file, line_num, col_num))
}
