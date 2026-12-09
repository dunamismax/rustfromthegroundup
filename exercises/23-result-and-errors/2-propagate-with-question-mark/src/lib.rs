//! # Exercise 2: Chaining Steps With `?`
//!
//! Implement two functions:
//! - `parse_pair(line: &str) -> Result<(i32, i32), String>`: split `line` on
//!   `','` (`split_once(',')`), trim each half, and parse both halves as `i32`
//!   (returning `Err` on missing comma or non-integer text).
//! - `divide_pair(line: &str) -> Result<i32, String>`: call `parse_pair(line)?`,
//!   return `Err` if the second integer is `0`, and return `Ok(a / b)`
//!   otherwise.

pub fn parse_pair(line: &str) -> Result<(i32, i32), String> {
    let _ = line;
    todo!()
}

pub fn divide_pair(line: &str) -> Result<i32, String> {
    let _ = line;
    todo!()
}
