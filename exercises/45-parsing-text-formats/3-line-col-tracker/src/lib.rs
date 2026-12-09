//! # Exercise 3: UTF-8-Safe Line and Column Lookup
//!
//! Implement `line_and_col(input: &str, byte_offset: usize) -> Option<(usize, usize)>`:
//! - Return `None` if `byte_offset > input.len()` or `!input.is_char_boundary(byte_offset)`.
//! - Otherwise compute the 1-based `(line, col)` at `byte_offset` in Unicode
//!   scalar values (`char`s), starting at `(1, 1)`.
//! - Every `'\n'` increments `line` by 1 and resets `col` to 1; ignore `'\r'`
//!   when advancing `col` so LF and CRLF inputs agree on column numbers.

pub fn line_and_col(input: &str, byte_offset: usize) -> Option<(usize, usize)> {
    let _ = (input, byte_offset);
    todo!()
}
