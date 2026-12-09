//! # Exercise 3: Streaming Line and Character Counts
//!
//! Implement `count_lines_and_chars(path: &Path) -> Result<(usize, usize), String>`:
//! - Open `path` with `File::open` and stream it with `BufReader` and a reused
//!   `String` buffer (`read_line`).
//! - Count total lines and total characters excluding trailing `\r` and `\n`
//!   line-ending characters on each line (`trim_end_matches(['\r', '\n'])`).
//! - Return a descriptive `Err` mentioning `path.display()` if opening or
//!   reading fails (never panic on missing files).

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn count_lines_and_chars(path: &Path) -> Result<(usize, usize), String> {
    let file = File::open(path).map_err(|e| format!("failed to open '{}': {e}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut buf = String::new();
    let mut lines: usize = 0;
    let mut chars: usize = 0;

    loop {
        buf.clear();
        let bytes = reader
            .read_line(&mut buf)
            .map_err(|e| format!("failed to read '{}': {e}", path.display()))?;
        if bytes == 0 {
            break;
        }
        lines += 1;
        chars += buf.trim_end_matches(['\r', '\n']).chars().count();
    }

    Ok((lines, chars))
}
