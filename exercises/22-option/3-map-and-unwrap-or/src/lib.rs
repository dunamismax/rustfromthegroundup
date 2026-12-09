//! # Exercise 3: Transforming Options With `map` and `unwrap_or`
//!
//! Implement two panic-free functions using `Option::map` and `unwrap_or`:
//! - `label_bytes_or_zero(label: Option<&str>) -> usize`: return the byte
//!   length of the string inside `Some`, or `0` for `None`.
//! - `doubled_or_fallback(value: Option<i32>, fallback: i32) -> i32`: return
//!   double the integer inside `Some`, or `fallback` for `None`.

pub fn label_bytes_or_zero(label: Option<&str>) -> usize {
    let _ = label;
    todo!()
}

pub fn doubled_or_fallback(value: Option<i32>, fallback: i32) -> i32 {
    let _ = (value, fallback);
    todo!()
}
