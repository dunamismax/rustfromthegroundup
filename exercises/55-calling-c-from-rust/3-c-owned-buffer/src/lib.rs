//! # Exercise 3: RAII Ownership for a C-Allocated String
//!
//! `c_src/upper.c` exports `char *c_ascii_upper_copy(const char *input)` (which
//! returns a `malloc`-allocated uppercase copy) and
//! `void c_release_buffer(char *ptr)` (which calls `free`). Implement
//! `ascii_upper_via_c` so it converts `input` with `CString::new`, calls
//! `c_ascii_upper_copy`, wraps the returned pointer in a `Drop` guard that
//! frees it via `c_release_buffer`, copies the text into a Rust `String`, and
//! returns `Err` if `input` contains an interior NUL byte.

/// Returns an ASCII-uppercased copy of `input` produced by C and freed by C.
pub fn ascii_upper_via_c(_input: &str) -> Result<String, String> {
    todo!(
        "call c_ascii_upper_copy, wrap in a Drop guard calling c_release_buffer, and copy to String"
    )
}
