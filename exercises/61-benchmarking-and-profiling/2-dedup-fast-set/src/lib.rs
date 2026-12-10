//! # Exercise 2: Eliminate an O(N^2) Duplicate-Check Hot Spot
//!
//! Implement `dedup_preserve_order<'a>(items: &[&'a str]) -> Vec<&'a str>` in
//! O(N) average time using a `HashSet<&'a str>` instead of scanning the output
//! `Vec` on every item. Keep the first occurrence of each distinct string in
//! its original order.

#[must_use]
pub fn dedup_preserve_order<'a>(_items: &[&'a str]) -> Vec<&'a str> {
    todo!("preserve first occurrence of each string in O(N) time with HashSet")
}
