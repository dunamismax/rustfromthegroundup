//! # Exercise 3: Paired Rust Allocation and Free Across FFI
//!
//! Implement `rust_join_pair` so it takes two NUL-terminated UTF-8 C strings
//! `left` and `right`, formats `"{left}:{right}"`, and returns a newly
//! allocated C string via `CString::into_raw()` (or null if either pointer is
//! null or invalid UTF-8). Implement `rust_drop_pair` so it reclaims and frees
//! a non-null pointer with `CString::from_raw` and treats null as a safe no-op.

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;

/// Allocates `"{left}:{right}"` on Rust's heap; free with `rust_drop_pair`.
///
/// # Safety
///
/// When non-null, `left` and `right` must point to valid NUL-terminated C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_join_pair(left: *const c_char, right: *const c_char) -> *mut c_char {
    if left.is_null() || right.is_null() {
        return ptr::null_mut();
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Both pointers were checked non-null and the caller
        // guarantees they point to valid NUL-terminated C strings.
        let left_str = unsafe { CStr::from_ptr(left) };
        let right_str = unsafe { CStr::from_ptr(right) };

        let (Ok(l), Ok(r)) = (left_str.to_str(), right_str.to_str()) else {
            return ptr::null_mut();
        };

        match CString::new(format!("{l}:{r}")) {
            Ok(c_string) => c_string.into_raw(),
            Err(_) => ptr::null_mut(),
        }
    }));

    result.unwrap_or(ptr::null_mut())
}

/// Frees a string previously returned by `rust_join_pair` (null is a no-op).
///
/// # Safety
///
/// `ptr` must be null or a live pointer returned by `rust_join_pair`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_drop_pair(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }

    // SAFETY: `ptr` is non-null and came from `CString::into_raw` inside
    // `rust_join_pair`, so reclaiming and dropping it frees it on Rust's heap.
    let _reclaimed = unsafe { CString::from_raw(ptr) };
}
