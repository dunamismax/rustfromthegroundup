//! # Exercise 1: Three-Way Mutable Split
//!
//! Write `split_three_mut` so it splits a mutable slice `values` into three
//! non-overlapping mutable slices: `0..first`, `first..second`, and
//! `second..values.len()`. Return `None` if `first > second` or
//! `second > values.len()`. Use `slice::from_raw_parts_mut` inside an `unsafe`
//! block with a `// SAFETY:` comment explaining why the three sub-slices are
//! valid and disjoint.

use std::slice;

/// Splits `values` into three disjoint mutable sub-slices, or returns `None`
/// if `first <= second <= values.len()` does not hold.
pub fn split_three_mut<T>(
    values: &mut [T],
    first: usize,
    second: usize,
) -> Option<(&mut [T], &mut [T], &mut [T])> {
    let len = values.len();
    // Enforce the invariant up front so no safe caller can produce overlapping
    // or out-of-bounds slices.
    if first > second || second > len {
        return None;
    }

    let ptr = values.as_mut_ptr();

    // SAFETY:
    // - `ptr` comes from `&mut [T]`, so it is non-null, aligned for `T`, and
    //   valid for reads and writes across `len` initialized elements.
    // - `first <= second <= len` guarantees that `0..first`, `first..second`,
    //   and `second..len` are disjoint, stay within the allocation, and none
    //   of the lengths (`first`, `second - first`, `len - second`) underflow.
    // - Both `ptr.add(first)` and `ptr.add(second)` stay within or one past
    //   the end of the slice allocation.
    unsafe {
        Some((
            slice::from_raw_parts_mut(ptr, first),
            slice::from_raw_parts_mut(ptr.add(first), second - first),
            slice::from_raw_parts_mut(ptr.add(second), len - second),
        ))
    }
}
