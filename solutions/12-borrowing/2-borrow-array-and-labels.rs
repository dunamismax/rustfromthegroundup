//! # Exercise 2: Borrow Arrays and Strings Together
//!
//! Implement two read-only borrowing functions:
//! - `count_above_borrowed(scores: &[i32; 5], threshold: i32) -> usize`:
//!   count how many elements in the borrowed array are `>= threshold`.
//! - `both_start_with(first: &str, second: &str, prefix: &str) -> bool`:
//!   return `true` only if BOTH borrowed strings start with `prefix`.

pub fn count_above_borrowed(scores: &[i32; 5], threshold: i32) -> usize {
    let mut matches: usize = 0;
    for score in scores {
        if *score >= threshold {
            matches += 1;
        }
    }
    matches
}

pub fn both_start_with(first: &str, second: &str, prefix: &str) -> bool {
    first.starts_with(prefix) && second.starts_with(prefix)
}
