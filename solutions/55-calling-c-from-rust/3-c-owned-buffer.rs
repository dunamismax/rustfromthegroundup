//! # Exercise 3: RAII Ownership for a C-Allocated String
//!
//! `c_src/upper.c` exports `char *c_ascii_upper_copy(const char *input)` (which
//! returns a `malloc`-allocated uppercase copy) and
//! `void c_release_buffer(char *ptr)` (which calls `free`). Implement
//! `ascii_upper_via_c` so it converts `input` with `CString::new`, calls
//! `c_ascii_upper_copy`, wraps the returned pointer in a `Drop` guard that
//! frees it via `c_release_buffer`, copies the text into a Rust `String`, and
//! returns `Err` if `input` contains an interior NUL byte.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

unsafe extern "C" {
    fn c_ascii_upper_copy(input: *const c_char) -> *mut c_char;
    fn c_release_buffer(ptr: *mut c_char);
}

/// RAII wrapper ensuring any `malloc`-allocated buffer from `c_ascii_upper_copy`
/// is always freed by C's `c_release_buffer`, even on early error returns.
struct CBufferGuard {
    ptr: *mut c_char,
}

impl Drop for CBufferGuard {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` was allocated by `c_ascii_upper_copy` (via C's
        // `malloc`) and is freed once here via C's `free`.
        unsafe {
            c_release_buffer(self.ptr);
        }
        self.ptr = ptr::null_mut();
    }
}

/// Returns an ASCII-uppercased copy of `input` produced by C and freed by C.
pub fn ascii_upper_via_c(input: &str) -> Result<String, String> {
    let c_input =
        CString::new(input).map_err(|_| "input contains interior NUL byte".to_string())?;

    // SAFETY: `c_input.as_ptr()` points to a valid NUL-terminated C string.
    let raw = unsafe { c_ascii_upper_copy(c_input.as_ptr()) };
    if raw.is_null() {
        return Err("C allocation failed".to_string());
    }

    let guard = CBufferGuard { ptr: raw };

    // SAFETY: `guard.ptr` is non-null, NUL-terminated, and alive until `guard`
    // drops at the end of this function.
    let c_str = unsafe { CStr::from_ptr(guard.ptr) };
    let text = c_str
        .to_str()
        .map_err(|e| format!("C buffer is not valid UTF-8: {e}"))?;
    Ok(text.to_string())
}
