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
pub unsafe fn get_unchecked_copy(_slice: &[i32], _index: usize) -> i32 {
    todo!("dereference slice.as_ptr().add(index) inside an unsafe block")
}

/// Safe wrapper that validates `index < slice.len()` before calling
/// `get_unchecked_copy`.
pub fn get_checked_copy(_slice: &[i32], _index: usize) -> Option<i32> {
    todo!("check bounds and delegate to get_unchecked_copy")
}
