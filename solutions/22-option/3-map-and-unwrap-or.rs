//! # Exercise 3: Transforming Options With `map` and `unwrap_or`
//!
//! Implement two panic-free functions using `Option::map` and `unwrap_or`:
//! - `label_bytes_or_zero(label: Option<&str>) -> usize`: return the byte
//!   length of the string inside `Some`, or `0` for `None`.
//! - `doubled_or_fallback(value: Option<i32>, fallback: i32) -> i32`: return
//!   double the integer inside `Some`, or `fallback` for `None`.

fn double(n: i32) -> i32 {
    n * 2
}

pub fn label_bytes_or_zero(label: Option<&str>) -> usize {
    label.map(str::len).unwrap_or(0)
}

pub fn doubled_or_fallback(value: Option<i32>, fallback: i32) -> i32 {
    value.map(double).unwrap_or(fallback)
}
