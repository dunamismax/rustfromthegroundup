//! # Exercise 2: Borrow Arrays and Strings Together
//!
//! Implement two read-only borrowing functions:
//! - `count_above_borrowed(scores: &[i32; 5], threshold: i32) -> usize`:
//!   count how many elements in the borrowed array are `>= threshold`.
//! - `both_start_with(first: &str, second: &str, prefix: &str) -> bool`:
//!   return `true` only if BOTH borrowed strings start with `prefix`.

pub fn count_above_borrowed(scores: &[i32; 5], threshold: i32) -> usize {
    let _ = scores;
    let _ = threshold;
    todo!()
}

pub fn both_start_with(first: &str, second: &str, prefix: &str) -> bool {
    let _ = first;
    let _ = second;
    let _ = prefix;
    todo!()
}
