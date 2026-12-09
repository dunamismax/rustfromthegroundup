//! # Exercise 3: UTF-8-Safe Line and Column Lookup
//!
//! Implement `line_and_col(input: &str, byte_offset: usize) -> Option<(usize, usize)>`:
//! - Return `None` if `byte_offset > input.len()` or `!input.is_char_boundary(byte_offset)`.
//! - Otherwise compute the 1-based `(line, col)` at `byte_offset` in Unicode
//!   scalar values (`char`s), starting at `(1, 1)`.
//! - Every `'\n'` increments `line` by 1 and resets `col` to 1; ignore `'\r'`
//!   when advancing `col` so LF and CRLF inputs agree on column numbers.

pub fn line_and_col(input: &str, byte_offset: usize) -> Option<(usize, usize)> {
    if byte_offset > input.len() || !input.is_char_boundary(byte_offset) {
        return None;
    }

    let mut line: usize = 1;
    let mut col: usize = 1;
    for ch in input[..byte_offset].chars() {
        if ch == '\n' {
            line += 1;
            col = 1;
        } else if ch != '\r' {
            col += 1;
        }
    }

    Some((line, col))
}
