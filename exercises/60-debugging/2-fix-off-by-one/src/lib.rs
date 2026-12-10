//! # Exercise 2: Fix an Off-by-One Binary Search
//!
//! Implement `first_at_least(sorted: &[i32], target: i32) -> Option<usize>` to
//! return the smallest index `i` such that `sorted[i] >= target`, or `None` if
//! every element is smaller than `target` (or the slice is empty). Be careful
//! with empty slices, single-element slices, duplicates, and targets equal to
//! the last element.

#[must_use]
pub fn first_at_least(_sorted: &[i32], _target: i32) -> Option<usize> {
    todo!("find the first index where sorted[i] >= target without off-by-one bugs")
}
