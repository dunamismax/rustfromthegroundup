//! # Exercise 3: Testable `BufRead` Tally
//!
//! Implement `tally_stream<R: BufRead>(mut reader: R) -> Result<(usize, i64), String>`:
//! - Read all lines until EOF (`read_line` returns `Ok(0)`).
//! - Ignore blank or whitespace-only lines (handle both `\n` and `\r\n`).
//! - Parse each non-blank line as an `i64`, counting valid numbers and summing
//!   them into `(count, sum)`.
//! - If any non-blank line fails to parse as `i64`, return an `Err` naming the
//!   1-based line number (for example `"line 2: invalid integer 'abc'"`).

use std::io::BufRead;

pub fn tally_stream<R: BufRead>(mut reader: R) -> Result<(usize, i64), String> {
    let _ = &mut reader;
    todo!()
}
