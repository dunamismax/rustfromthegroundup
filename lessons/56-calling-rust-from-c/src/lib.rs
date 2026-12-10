//! # Lesson 56: Calling Rust from C
//!
//! Part 7: Under the Hood (Library Exports). First published 2026-12-09.
//!
//! Exports C-callable functions from a Rust `staticlib` using
//! `#[unsafe(no_mangle)] extern "C"`, guards every FFI entry point with a
//! panic boundary and status codes, and pairs a Rust-allocated C string with a
//! matching Rust free function so a C host program can link and call Rust
//! cleanly on Linux, macOS, and Windows.

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

// --- LESSON START ---

// In Lesson 55 Rust called C. Here we flip the direction: a C program links
// against a Rust STATIC LIBRARY (`crate-type = ["rlib", "staticlib"]` in
// `Cargo.toml`) and calls Rust functions directly!
//
// Two ingredients make a Rust function callable from C:
//   1. `#[unsafe(no_mangle)]` (required syntax in Rust 2024): normally `rustc`
//      applies NAME MANGLING, renaming `rust_add_checked` to a long hashed
//      symbol so crates never collide. `#[unsafe(no_mangle)]` keeps the exact
//      C symbol name `rust_add_checked` (it is `unsafe` because two symbols
//      with the same unmangled name cause undefined linker collisions).
//   2. `pub extern "C" fn`: emits the function using the C calling convention
//      (ABI) rather than Rust's internal calling convention.
//
// Just as in Lesson 55, shared structs must carry `#[repr(C)]` so C and Rust
// agree on field order and alignment.

/// Metrics returned to C callers via an out-pointer (matches `include/rust_metrics.h`).
#[repr(C)]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TextMetrics {
    pub bytes: usize,
    pub words: usize,
    pub lines: usize,
}

/// Adds two 64-bit integers and writes the sum to `*out`.
///
/// Status codes:
/// - `0`: success
/// - `-1`: `out` was NULL
/// - `-2`: signed 64-bit overflow
///
/// # Safety
///
/// When non-null, `out` must be aligned and valid for a write of one `i64`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_add_checked(a: i64, b: i64, out: *mut i64) -> i32 {
    if out.is_null() {
        return -1;
    }

    match a.checked_add(b) {
        Some(sum) => {
            // SAFETY: We checked `!out.is_null()`, and the caller guarantees
            // `out` points to valid, aligned writable storage for `i64`.
            unsafe {
                *out = sum;
            }
            0
        }
        None => -2,
    }
}

/// Counts bytes, whitespace-separated words, and lines in a NUL-terminated
/// UTF-8 C string, writing the result into `*out`.
///
/// Status codes:
/// - `0`: success
/// - `-1`: `text` or `out` was NULL
/// - `-2`: `text` was not valid UTF-8
/// - `-3`: an unexpected panic was caught at the FFI boundary
///
/// # Safety
///
/// When non-null, `text` must point to a valid NUL-terminated C string and
/// `out` must be aligned and valid for writing one `TextMetrics`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_text_metrics(text: *const c_char, out: *mut TextMetrics) -> i32 {
    if text.is_null() || out.is_null() {
        return -1;
    }

    // PANIC BOUNDARY: Unwinding a Rust panic across an `extern "C"` boundary
    // aborts the entire host process (and in older ABIs was UB). Wrapping FFI
    // bodies in `std::panic::catch_unwind` lets us convert any unexpected
    // panic into a clean C error code instead of crashing the C caller.
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: We checked `!text.is_null()`, and the caller guarantees
        // `text` points to a valid NUL-terminated C string for this call.
        let c_str = unsafe { CStr::from_ptr(text) };
        let Ok(s) = c_str.to_str() else {
            return -2;
        };

        let metrics = TextMetrics {
            bytes: s.len(),
            words: s.split_whitespace().count(),
            lines: s.lines().count(),
        };

        // SAFETY: We checked `!out.is_null()`, and the caller guarantees `out`
        // points to valid, aligned writable storage for `TextMetrics`.
        unsafe {
            *out = metrics;
        }
        0
    }));

    result.unwrap_or(-3)
}

/// Allocates a formatted badge string (`"[L<level>] <name>"`) on Rust's heap
/// and returns ownership as a NUL-terminated `*mut c_char`.
///
/// Returns NULL if `name` is NULL, invalid UTF-8, or empty. Every non-null
/// pointer returned here MUST be freed by passing it to [`rust_free_string`]
/// (never C's `free()`!).
///
/// # Safety
///
/// When non-null, `name` must point to a valid NUL-terminated C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_format_badge(name: *const c_char, level: u32) -> *mut c_char {
    if name.is_null() {
        return std::ptr::null_mut();
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: We checked `!name.is_null()`, and the caller guarantees
        // `name` points to a valid NUL-terminated C string for this call.
        let c_str = unsafe { CStr::from_ptr(name) };
        let Ok(name_str) = c_str.to_str() else {
            return std::ptr::null_mut();
        };
        let trimmed = name_str.trim();
        if trimmed.is_empty() {
            return std::ptr::null_mut();
        }

        let formatted = format!("[L{level}] {trimmed}");
        match CString::new(formatted) {
            // `CString::into_raw` transfers heap ownership out of Rust so
            // Rust does NOT drop the buffer when this function returns.
            Ok(c_string) => c_string.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }));

    result.unwrap_or(std::ptr::null_mut())
}

/// Frees a string previously returned by [`rust_format_badge`].
///
/// Passing NULL is a safe no-op, matching C's `free(NULL)` convention.
///
/// # Safety
///
/// `ptr` must either be NULL or be a pointer returned by [`rust_format_badge`]
/// that has not yet been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_free_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }

    // SAFETY: `ptr` is non-null and was created by `CString::into_raw` inside
    // `rust_format_badge`, so reconstructing `CString` frees it cleanly on
    // Rust's allocator when dropped at the end of this scope.
    let _reclaimed = unsafe { CString::from_raw(ptr) };
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Export Rust functions to C with `#[unsafe(no_mangle)] pub extern "C" fn`
//    and `crate-type = ["rlib", "staticlib"]` in `Cargo.toml`.
// 2. Always check incoming raw pointers for NULL before dereferencing them.
// 3. Guard FFI entry points with a panic boundary (`catch_unwind`) and return
//    plain integer status codes (or NULL) instead of letting panics cross FFI.
// 4. Keep ownership symmetric: strings allocated by Rust (`CString::into_raw`)
//    must be freed by Rust (`rust_free_string` -> `CString::from_raw`), never
//    by C's `free()`.

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn add_checked_handles_sum_null_and_overflow() {
        let mut out = 0_i64;
        // SAFETY: `&raw mut out` is valid, aligned storage for `i64`.
        assert_eq!(unsafe { rust_add_checked(19, 23, &raw mut out) }, 0);
        assert_eq!(out, 42);

        // SAFETY: NULL is explicitly handled by returning -1.
        assert_eq!(unsafe { rust_add_checked(1, 2, ptr::null_mut()) }, -1);

        // SAFETY: `&raw mut out` is valid, aligned storage for `i64`.
        assert_eq!(unsafe { rust_add_checked(i64::MAX, 1, &raw mut out) }, -2);
    }

    #[test]
    fn text_metrics_handles_valid_null_and_invalid_utf8() {
        let sample = CString::new("Hello from C\nlinking Rust\n").expect("valid C string");
        let mut metrics = TextMetrics::default();

        // SAFETY: Both pointers are valid and properly aligned.
        let rc = unsafe { rust_text_metrics(sample.as_ptr(), &raw mut metrics) };
        assert_eq!(rc, 0);
        assert_eq!(
            metrics,
            TextMetrics {
                bytes: 26,
                words: 5,
                lines: 2,
            }
        );

        // SAFETY: NULL arguments are explicitly handled by returning -1.
        assert_eq!(
            unsafe { rust_text_metrics(ptr::null(), &raw mut metrics) },
            -1
        );
        assert_eq!(
            unsafe { rust_text_metrics(sample.as_ptr(), ptr::null_mut()) },
            -1
        );

        let bad_utf8: [u8; 3] = [0xff, 0xfe, 0x00];
        // SAFETY: `bad_utf8` is NUL-terminated and `&raw mut metrics` is valid.
        let bad_rc =
            unsafe { rust_text_metrics(bad_utf8.as_ptr().cast::<c_char>(), &raw mut metrics) };
        assert_eq!(bad_rc, -2);
    }

    #[test]
    fn format_badge_and_free_string_roundtrip_without_leaks() {
        let name = CString::new("Ada").expect("valid name");
        // SAFETY: `name.as_ptr()` is a valid NUL-terminated C string.
        let raw = unsafe { rust_format_badge(name.as_ptr(), 7) };
        assert!(!raw.is_null());

        // SAFETY: `raw` is a non-null NUL-terminated string from `rust_format_badge`.
        let text = unsafe { CStr::from_ptr(raw) }
            .to_str()
            .expect("badge is valid UTF-8")
            .to_string();
        assert_eq!(text, "[L7] Ada");

        // SAFETY: `raw` was returned by `rust_format_badge` and has not been freed.
        unsafe { rust_free_string(raw) };

        // NULL and blank names return NULL; freeing NULL is a safe no-op.
        // SAFETY: NULL is explicitly handled.
        assert!(unsafe { rust_format_badge(ptr::null(), 1) }.is_null());
        let blank = CString::new("   ").expect("valid C string");
        // SAFETY: `blank.as_ptr()` is a valid NUL-terminated C string.
        assert!(unsafe { rust_format_badge(blank.as_ptr(), 1) }.is_null());
        // SAFETY: NULL is explicitly a safe no-op.
        unsafe { rust_free_string(ptr::null_mut()) };
    }
}
