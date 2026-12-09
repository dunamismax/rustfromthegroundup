//! # Exercise 3: Streaming Line and Character Counts
//!
//! Implement `count_lines_and_chars(path: &Path) -> Result<(usize, usize), String>`:
//! - Open `path` with `File::open` and stream it with `BufReader` and a reused
//!   `String` buffer (`read_line`).
//! - Count total lines and total characters excluding trailing `\r` and `\n`
//!   line-ending characters on each line (`trim_end_matches(['\r', '\n'])`).
//! - Return a descriptive `Err` mentioning `path.display()` if opening or
//!   reading fails (never panic on missing files).

use std::path::Path;

pub fn count_lines_and_chars(path: &Path) -> Result<(usize, usize), String> {
    let _ = path;
    todo!()
}
