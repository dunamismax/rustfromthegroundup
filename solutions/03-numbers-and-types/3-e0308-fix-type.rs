//! # Exercise 3: Fix Mismatched Types (`E0308`)
//!
//! This starter fails to compile with error `E0308` because `as_float` returns
//! an `i32` where an `f64` is expected. Run `cargo check -p x03-3-e0308-fix-type`,
//! read the error message, and fix the conversion so the crate compiles cleanly.

pub fn as_float(whole: i32) -> f64 {
    // Convert `i32` to `f64` explicitly with `as`.
    whole as f64
}
