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
    let mut line = String::new();
    let mut line_num: usize = 0;
    let mut count: usize = 0;
    let mut sum: i64 = 0;

    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("read error: {e}"))?;
        if n == 0 {
            break; // EOF
        }
        line_num += 1;

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let value: i64 = trimmed
            .parse()
            .map_err(|_| format!("line {line_num}: invalid integer '{trimmed}'"))?;
        count += 1;
        sum += value;
    }

    Ok((count, sum))
}
