//! # Exercise 2: Indexing With `enumerate` and Pairing With `zip`
//!
//! Implement two functions:
//! - `numbered_list(items: &[&str]) -> Vec<String>`: format each item as
//!   `"1. item"`, `"2. item"`, ... (1-based numbering) using `.enumerate()`.
//! - `pair_scores(names: &[&str], scores: &[u32]) -> Vec<String>`: pair each
//!   name with its matching score using `.zip()` and format as `"name: score"`,
//!   stopping at the shorter slice.

pub fn numbered_list(items: &[&str]) -> Vec<String> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| format!("{}. {item}", i + 1))
        .collect()
}

pub fn pair_scores(names: &[&str], scores: &[u32]) -> Vec<String> {
    names
        .iter()
        .zip(scores.iter())
        .map(|(name, score)| format!("{name}: {score}"))
        .collect()
}
