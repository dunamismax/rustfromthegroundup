//! # Exercise 3: Count Case-Insensitive Matches Without Inner Allocations
//!
//! Implement `count_matching_tokens(lines: &[&str], targets: &[&str]) -> usize`
//! that counts how many whitespace-separated tokens across `lines` match any
//! entry in `targets` (ASCII case-insensitively). Pre-normalize `targets` once
//! into a `HashSet<String>` and reuse a single scratch `String` buffer in the
//! loop.

use std::collections::HashSet;

#[must_use]
pub fn count_matching_tokens(lines: &[&str], targets: &[&str]) -> usize {
    let target_set: HashSet<String> = targets.iter().map(|t| t.to_ascii_lowercase()).collect();
    if target_set.is_empty() {
        return 0;
    }

    let mut scratch = String::with_capacity(32);
    let mut hits = 0;
    for line in lines {
        for token in line.split_whitespace() {
            scratch.clear();
            scratch.push_str(token);
            scratch.make_ascii_lowercase();
            if target_set.contains(&scratch) {
                hits += 1;
            }
        }
    }
    hits
}
