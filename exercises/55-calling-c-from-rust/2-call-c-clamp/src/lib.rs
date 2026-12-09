//! # Exercise 2: Calling a C Slice Function
//!
//! This package's `build.rs` compiles `c_src/clamp.c`, which exports
//! `size_t c_clamp_slice(int32_t *values, size_t len, int32_t lo, int32_t hi)`.
//! Declare `c_clamp_slice` inside an `unsafe extern "C"` block and implement
//! the safe wrapper `clamp_all` so it returns `Err` when `lo > hi`, calls
//! `c_clamp_slice` with a `// SAFETY:` comment otherwise, and returns the
//! number of clamped elements.

/// Clamps every element of `values` into `[lo, hi]` using the C helper and
/// returns how many elements were modified.
pub fn clamp_all(_values: &mut [i32], _lo: i32, _hi: i32) -> Result<usize, String> {
    todo!("validate lo <= hi, then call unsafe extern \"C\" c_clamp_slice")
}
