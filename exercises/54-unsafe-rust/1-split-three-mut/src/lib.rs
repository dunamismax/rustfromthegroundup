//! # Exercise 1: Three-Way Mutable Split
//!
//! Write `split_three_mut` so it splits a mutable slice `values` into three
//! non-overlapping mutable slices: `0..first`, `first..second`, and
//! `second..values.len()`. Return `None` if `first > second` or
//! `second > values.len()`. Use `slice::from_raw_parts_mut` inside an `unsafe`
//! block with a `// SAFETY:` comment explaining why the three sub-slices are
//! valid and disjoint.

/// Splits `values` into three disjoint mutable sub-slices, or returns `None`
/// if `first <= second <= values.len()` does not hold.
pub fn split_three_mut<T>(
    _values: &mut [T],
    _first: usize,
    _second: usize,
) -> Option<(&mut [T], &mut [T], &mut [T])> {
    todo!("validate bounds, then split with slice::from_raw_parts_mut")
}
