//! # Exercise 3: Line Search and `grep` Exit Codes
//!
//! Implement `search_reader<R: BufRead>(mut reader: R, query: &str, ignore_case: bool) -> io::Result<Vec<(usize, String)>>`
//! and `grep_exit_code(matches: usize, errors: usize) -> u8`:
//! - `search_reader` reads lines (stripping trailing `\r` and `\n`) and returns
//!   1-based `(line_number, line_text)` pairs for every line containing `query`
//!   (empty `query` matches nothing).
//! - `grep_exit_code` returns `2` when `errors > 0`, `0` when `matches > 0`,
//!   and `1` otherwise.

use std::io::{self, BufRead};

pub fn search_reader<R: BufRead>(
    mut reader: R,
    query: &str,
    ignore_case: bool,
) -> io::Result<Vec<(usize, String)>> {
    let _ = (&mut reader, query, ignore_case);
    todo!()
}

pub fn grep_exit_code(matches: usize, errors: usize) -> u8 {
    let _ = (matches, errors);
    todo!()
}
