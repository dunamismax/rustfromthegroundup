//! # Exercise 2: Exporting a UTF-8 Character Counter to C
//!
//! Implement `rust_char_count` so it checks whether `text` or `out` is null
//! (returning `-1`), reads `text` with `CStr::from_ptr`, validates UTF-8
//! (returning `-2` if invalid), writes the number of Unicode scalar values
//! (`s.chars().count()`) to `*out`, and returns `0`. Guard the body with
//! `std::panic::catch_unwind` (returning `-3` if a panic occurs).

use std::ffi::c_char;

/// Counts Unicode scalar values in a NUL-terminated UTF-8 C string.
///
/// # Safety
///
/// When non-null, `text` must point to a valid NUL-terminated C string and
/// `out` must be aligned and valid for writing one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_char_count(_text: *const c_char, _out: *mut usize) -> i32 {
    todo!("validate pointers, decode CStr as UTF-8, count chars, and write *out")
}
