//! # Exercise 1: Filtering and Mapping Pipelines
//!
//! Implement two functions using iterator chains (`iter`, `filter`, `map`,
//! `collect`):
//! - `squares_of_evens(nums: &[i32]) -> Vec<i32>`: keep only even numbers from
//!   `nums` and return a `Vec<i32>` of their squares (`n * n`).
//! - `long_uppercase(words: &[&str], min_len: usize) -> Vec<String>`: keep
//!   words whose byte length is at least `min_len` and return their uppercase
//!   forms via `.to_uppercase()`.

pub fn squares_of_evens(nums: &[i32]) -> Vec<i32> {
    nums.iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect()
}

pub fn long_uppercase(words: &[&str], min_len: usize) -> Vec<String> {
    words
        .iter()
        .filter(|&&word| word.len() >= min_len)
        .map(|word| word.to_uppercase())
        .collect()
}
