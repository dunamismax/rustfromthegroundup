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
    if query.is_empty() {
        return Ok(Vec::new());
    }

    let needle = if ignore_case {
        query.to_lowercase()
    } else {
        query.to_string()
    };

    let mut line = String::new();
    let mut line_num: usize = 0;
    let mut results = Vec::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        line_num += 1;
        let clean = line.trim_end_matches(['\r', '\n']);
        let matched = if ignore_case {
            clean.to_lowercase().contains(&needle)
        } else {
            clean.contains(&needle)
        };
        if matched {
            results.push((line_num, clean.to_string()));
        }
    }

    Ok(results)
}

pub fn grep_exit_code(matches: usize, errors: usize) -> u8 {
    if errors > 0 {
        2
    } else if matches > 0 {
        0
    } else {
        1
    }
}
