//! # Exercise 3: Overflow-Proof Subslice Extraction (100% Safe Rust)
//!
//! Implement `checked_subslice<T>(slice: &[T], start: usize, len: usize) -> Option<&[T]>`
//! in 100% safe Rust without panicking or overflowing `start + len` even when
//! callers pass `usize::MAX`.

#[must_use]
pub fn checked_subslice<T>(slice: &[T], start: usize, len: usize) -> Option<&[T]> {
    // `checked_add` guards against wrap-around (`usize::MAX + 1 == 0`) that
    // could silently pass a naive bounds check in release mode.
    let end = start.checked_add(len)?;
    slice.get(start..end)
}
