//! # Lesson 56: Calling Rust from C (Demo Runner)
//!
//! Part 7: Under the Hood. First published 2026-12-09.
//!
//! Exercises the C-ABI functions exported by `src/lib.rs`. The integration test
//! `tests/c_host_link.rs` compiles `c_host/main.c` with your native C compiler,
//! links it against this package's Rust `staticlib`, and runs the resulting C
//! executable.
//!
//! Run it with: `cargo run -p l56-calling-rust-from-c`

use std::ffi::{CStr, CString};

use l56_calling_rust_from_c::{
    TextMetrics, rust_add_checked, rust_format_badge, rust_free_string, rust_text_metrics,
};

fn main() {
    let mut sum = 0_i64;
    // SAFETY: `&raw mut sum` points to live, aligned writable storage for `i64`.
    let rc = unsafe { rust_add_checked(19, 23, &raw mut sum) };
    println!("rust_add_checked(19, 23): status = {rc}, sum = {sum}");

    // SAFETY: `&raw mut sum` points to live, aligned writable storage for `i64`.
    let ov = unsafe { rust_add_checked(i64::MAX, 1, &raw mut sum) };
    println!("rust_add_checked(i64::MAX, 1): status = {ov} (overflow caught)");

    let sample = CString::new("Hello from C\nlinking Rust\n").expect("literal has no NUL");
    let mut metrics = TextMetrics::default();
    // SAFETY: Both `sample.as_ptr()` and `&raw mut metrics` are valid and aligned.
    let mrc = unsafe { rust_text_metrics(sample.as_ptr(), &raw mut metrics) };
    println!(
        "rust_text_metrics: status = {mrc}, bytes = {}, words = {}, lines = {}",
        metrics.bytes, metrics.words, metrics.lines
    );

    let name = CString::new("Ada").expect("literal has no NUL");
    // SAFETY: `name.as_ptr()` is a valid NUL-terminated C string.
    let raw_badge = unsafe { rust_format_badge(name.as_ptr(), 7) };
    assert!(!raw_badge.is_null(), "badge formatting should succeed");

    // SAFETY: `raw_badge` is non-null and NUL-terminated until `rust_free_string`.
    let badge = unsafe { CStr::from_ptr(raw_badge) }
        .to_str()
        .expect("badge is valid UTF-8")
        .to_string();
    // SAFETY: `raw_badge` was allocated by `rust_format_badge` and is freed once.
    unsafe { rust_free_string(raw_badge) };
    println!("rust_format_badge: {badge:?} (freed by rust_free_string)");
}
