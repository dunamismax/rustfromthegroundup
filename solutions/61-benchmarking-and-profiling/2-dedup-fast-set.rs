//! # Exercise 2: Eliminate an O(N^2) Duplicate-Check Hot Spot
//!
//! Implement `dedup_preserve_order<'a>(items: &[&'a str]) -> Vec<&'a str>` in
//! O(N) average time using a `HashSet<&'a str>` instead of scanning the output
//! `Vec` on every item. Keep the first occurrence of each distinct string in
//! its original order.

use std::collections::HashSet;

#[must_use]
pub fn dedup_preserve_order<'a>(items: &[&'a str]) -> Vec<&'a str> {
    let mut seen = HashSet::with_capacity(items.len());
    let mut out = Vec::with_capacity(items.len());
    for &item in items {
        // `HashSet::insert` returns `true` only on the first time an element is seen.
        if seen.insert(item) {
            out.push(item);
        }
    }
    out
}
