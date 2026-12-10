//! # Exercise 3: Overflow-Proof Subslice Extraction (100% Safe Rust)
//!
//! Implement `checked_subslice<T>(slice: &[T], start: usize, len: usize) -> Option<&[T]>`
//! in 100% safe Rust without panicking or overflowing `start + len` even when
//! callers pass `usize::MAX`.

#[must_use]
pub fn checked_subslice<T>(_slice: &[T], _start: usize, _len: usize) -> Option<&[T]> {
    todo!("compute end with checked_add and use slice.get(start..end)")
}
