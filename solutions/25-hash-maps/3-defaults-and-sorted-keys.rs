//! # Exercise 3: Insert-If-Absent and Sorted Keys
//!
//! Implement two functions:
//! - `insert_if_absent(scores: &mut HashMap<String, i32>, name: String, default_score: i32) -> i32`:
//!   use `.entry(name).or_insert(default_score)` so existing scores are never
//!   overwritten, and return the resulting score for that key.
//! - `sorted_keys(scores: &HashMap<String, i32>) -> Vec<String>`: return all
//!   keys from `scores` in ascending alphabetical order.

use std::collections::HashMap;

pub fn insert_if_absent(
    scores: &mut HashMap<String, i32>,
    name: String,
    default_score: i32,
) -> i32 {
    *scores.entry(name).or_insert(default_score)
}

pub fn sorted_keys(scores: &HashMap<String, i32>) -> Vec<String> {
    let mut keys = Vec::new();
    for key in scores.keys() {
        keys.push(key.clone());
    }
    keys.sort();
    keys
}
