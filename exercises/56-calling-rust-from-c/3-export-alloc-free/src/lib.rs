//! # Exercise 3: Paired Rust Allocation and Free Across FFI
//!
//! Implement `rust_join_pair` so it takes two NUL-terminated UTF-8 C strings
//! `left` and `right`, formats `"{left}:{right}"`, and returns a newly
//! allocated C string via `CString::into_raw()` (or null if either pointer is
//! null or invalid UTF-8). Implement `rust_drop_pair` so it reclaims and frees
//! a non-null pointer with `CString::from_raw` and treats null as a safe no-op.

use std::ffi::c_char;

/// Allocates `"{left}:{right}"` on Rust's heap; free with `rust_drop_pair`.
///
/// # Safety
///
/// When non-null, `left` and `right` must point to valid NUL-terminated C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_join_pair(
    _left: *const c_char,
    _right: *const c_char,
) -> *mut c_char {
    todo!("decode left and right as UTF-8, format with ':', and return CString::into_raw")
}

/// Frees a string previously returned by `rust_join_pair` (null is a no-op).
///
/// # Safety
///
/// `ptr` must be null or a live pointer returned by `rust_join_pair`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_drop_pair(_ptr: *mut c_char) {
    todo!("reclaim non-null ptr with CString::from_raw")
}
