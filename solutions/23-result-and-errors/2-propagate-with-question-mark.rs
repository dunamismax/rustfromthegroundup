//! # Exercise 2: Chaining Steps With `?`
//!
//! Implement two functions:
//! - `parse_pair(line: &str) -> Result<(i32, i32), String>`: split `line` on
//!   `','` (`split_once(',')`), trim each half, and parse both halves as `i32`
//!   (returning `Err` on missing comma or non-integer text).
//! - `divide_pair(line: &str) -> Result<i32, String>`: call `parse_pair(line)?`,
//!   return `Err` if the second integer is `0`, and return `Ok(a / b)`
//!   otherwise.

fn parse_int(text: &str) -> Result<i32, String> {
    let trimmed = text.trim();
    match trimmed.parse::<i32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("not an integer: '{trimmed}'")),
    }
}

pub fn parse_pair(line: &str) -> Result<(i32, i32), String> {
    let Some((left, right)) = line.split_once(',') else {
        return Err(String::from("expected two comma-separated integers"));
    };
    let a = parse_int(left)?;
    let b = parse_int(right)?;
    Ok((a, b))
}

pub fn divide_pair(line: &str) -> Result<i32, String> {
    let (a, b) = parse_pair(line)?;
    if b == 0 {
        return Err(String::from("cannot divide by zero"));
    }
    Ok(a / b)
}
