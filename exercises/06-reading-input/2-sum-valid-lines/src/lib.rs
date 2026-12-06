//! # Exercise 2: Sum Valid Numbers Until EOF
//!
//! Implement `sum_valid_lines`: read lines from `reader` in a `loop` using
//! `read_line` until EOF (`Ok(0)`). Remember to `clear()` the buffer each
//! iteration, `trim()` each line, parse it as `i32`, add every valid integer
//! to a running total, and ignore blank or non-numeric lines.

use std::io::BufRead;

pub fn sum_valid_lines(reader: &mut impl BufRead) -> i32 {
    let _ = reader;
    todo!()
}
