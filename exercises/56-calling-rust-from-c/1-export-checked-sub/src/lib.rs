//! # Exercise 1: Exporting Checked Arithmetic to C
//!
//! Implement `rust_sub_checked` with `#[unsafe(no_mangle)]` and `extern "C"`
//! so it computes `a.checked_sub(b)`. Return `-1` if `out` is null, `-2` on
//! overflow (without writing to `out`), or write the difference to `*out`
//! inside an `unsafe` block with a `// SAFETY:` comment and return `0`.

/// Subtracts `b` from `a` and writes the result into `*out`.
///
/// # Safety
///
/// When non-null, `out` must be aligned and valid for writing one `i64`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_sub_checked(_a: i64, _b: i64, _out: *mut i64) -> i32 {
    todo!("check for null, use checked_sub, write *out, and return status code")
}
