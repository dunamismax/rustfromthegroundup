//! # Exercise 3: Count Case-Insensitive Matches Without Inner Allocations
//!
//! Implement `count_matching_tokens(lines: &[&str], targets: &[&str]) -> usize`
//! that counts how many whitespace-separated tokens across `lines` match any
//! entry in `targets` (ASCII case-insensitively). Pre-normalize `targets` once
//! into a `HashSet<String>` and reuse a single scratch `String` buffer in the
//! loop.

#[must_use]
pub fn count_matching_tokens(_lines: &[&str], _targets: &[&str]) -> usize {
    todo!("count ASCII case-insensitive token matches using HashSet and a reused buffer")
}
