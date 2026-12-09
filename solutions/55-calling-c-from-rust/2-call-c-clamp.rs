//! # Exercise 2: Calling a C Slice Function
//!
//! This package's `build.rs` compiles `c_src/clamp.c`, which exports
//! `size_t c_clamp_slice(int32_t *values, size_t len, int32_t lo, int32_t hi)`.
//! Declare `c_clamp_slice` inside an `unsafe extern "C"` block and implement
//! the safe wrapper `clamp_all` so it returns `Err` when `lo > hi`, calls
//! `c_clamp_slice` with a `// SAFETY:` comment otherwise, and returns the
//! number of clamped elements.

unsafe extern "C" {
    fn c_clamp_slice(values: *mut i32, len: usize, lo: i32, hi: i32) -> usize;
}

/// Clamps every element of `values` into `[lo, hi]` using the C helper and
/// returns how many elements were modified.
pub fn clamp_all(values: &mut [i32], lo: i32, hi: i32) -> Result<usize, String> {
    if lo > hi {
        return Err(format!("invalid range: lo ({lo}) > hi ({hi})"));
    }

    // SAFETY: `values.as_mut_ptr()` is valid for reads and writes across
    // `values.len()` contiguous `i32` elements (and `c_clamp_slice` returns 0
    // immediately without dereferencing when `len == 0`).
    let changed = unsafe { c_clamp_slice(values.as_mut_ptr(), values.len(), lo, hi) };
    Ok(changed)
}
