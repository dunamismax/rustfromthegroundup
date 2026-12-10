//! # Exercise 2: Exporting a UTF-8 Character Counter to C
//!
//! Implement `rust_char_count` so it checks whether `text` or `out` is null
//! (returning `-1`), reads `text` with `CStr::from_ptr`, validates UTF-8
//! (returning `-2` if invalid), writes the number of Unicode scalar values
//! (`s.chars().count()`) to `*out`, and returns `0`. Guard the body with
//! `std::panic::catch_unwind` (returning `-3` if a panic occurs).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Counts Unicode scalar values in a NUL-terminated UTF-8 C string.
///
/// # Safety
///
/// When non-null, `text` must point to a valid NUL-terminated C string and
/// `out` must be aligned and valid for writing one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_char_count(text: *const c_char, out: *mut usize) -> i32 {
    if text.is_null() || out.is_null() {
        return -1;
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: We checked `!text.is_null()`, and the caller guarantees
        // `text` points to a valid NUL-terminated C string for this call.
        let c_str = unsafe { CStr::from_ptr(text) };
        let Ok(s) = c_str.to_str() else {
            return -2;
        };

        let count = s.chars().count();
        // SAFETY: We checked `!out.is_null()`, and the caller guarantees `out`
        // points to valid, aligned writable storage for `usize`.
        unsafe {
            *out = count;
        }
        0
    }));

    result.unwrap_or(-3)
}
