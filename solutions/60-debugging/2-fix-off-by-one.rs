//! # Exercise 2: Fix an Off-by-One Binary Search
//!
//! Implement `first_at_least(sorted: &[i32], target: i32) -> Option<usize>` to
//! return the smallest index `i` such that `sorted[i] >= target`, or `None` if
//! every element is smaller than `target` (or the slice is empty). Be careful
//! with empty slices, single-element slices, duplicates, and targets equal to
//! the last element.

#[must_use]
pub fn first_at_least(sorted: &[i32], target: i32) -> Option<usize> {
    // Use half-open bounds `[low, high)` so `low == high` always converges to
    // the exact lower bound without underflowing `usize` on `mid - 1`.
    let mut low = 0usize;
    let mut high = sorted.len();

    while low < high {
        let mid = low + (high - low) / 2;
        if sorted[mid] < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }

    (low < sorted.len()).then_some(low)
}
