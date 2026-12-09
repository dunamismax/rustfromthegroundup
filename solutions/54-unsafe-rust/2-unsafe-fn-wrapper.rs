//! # Exercise 2: Wrapping an `unsafe fn` Safely
//!
//! Implement `get_unchecked_copy` as an `unsafe fn` that reads `slice[index]`
//! via `slice.as_ptr().add(index)` inside an explicit `unsafe` block with a
//! `// SAFETY:` comment. Then implement the safe wrapper `get_checked_copy` so
//! it verifies `index < slice.len()` before calling `get_unchecked_copy`,
//! returning `None` when out of bounds.

/// Reads the element at `index` without performing a runtime bounds check.
///
/// # Safety
///
/// The caller must guarantee that `index < slice.len()`.
pub unsafe fn get_unchecked_copy(slice: &[i32], index: usize) -> i32 {
    let ptr = slice.as_ptr();
    // SAFETY: The caller guarantees `index < slice.len()`, so `ptr.add(index)`
    // stays within the slice allocation, is properly aligned, and points to an
    // initialized `i32`.
    unsafe { *ptr.add(index) }
}

/// Safe wrapper that validates `index < slice.len()` before calling
/// `get_unchecked_copy`.
pub fn get_checked_copy(slice: &[i32], index: usize) -> Option<i32> {
    if index < slice.len() {
        // SAFETY: We just checked `index < slice.len()`, satisfying
        // `get_unchecked_copy`'s safety contract.
        Some(unsafe { get_unchecked_copy(slice, index) })
    } else {
        None
    }
}
