//! # Exercise 2: Sum Valid Numbers Until EOF
//!
//! Implement `sum_valid_lines`: read lines from `reader` in a `loop` using
//! `read_line` until EOF (`Ok(0)`). Remember to `clear()` the buffer each
//! iteration, `trim()` each line, parse it as `i32`, add every valid integer
//! to a running total, and ignore blank or non-numeric lines.

use std::io::BufRead;

pub fn sum_valid_lines(reader: &mut impl BufRead) -> i32 {
    let mut line = String::new();
    let mut total = 0;

    loop {
        // Clear the buffer before each read so previous lines do not stay appended.
        line.clear();
        match reader.read_line(&mut line) {
            // `|` matches either `Ok(0)` (EOF) or `Err(_)` (an I/O error).
            Ok(0) | Err(_) => break total,
            Ok(_) => {}
        }

        // `match` yields the parsed number on `Ok(n)` or skips the line with
        // `continue` on `Err(_)`, keeping blank and non-numeric lines out of `total`.
        let value = match line.trim().parse::<i32>() {
            Ok(n) => n,
            Err(_) => continue,
        };
        total += value;
    }
}
