//! # Exercise 3: Fix `E0133` Missing `unsafe` Block
//!
//! This function creates a raw pointer to a local integer and dereferences it
//! without an `unsafe` block, causing `E0133`. Fix the code by wrapping only
//! the dereference in an `unsafe` block and adding a `// SAFETY:` comment
//! explaining why the pointer is valid.

/// Reads `input` through a raw pointer and adds `delta`.
pub fn add_via_raw_ptr(input: i32, delta: i32) -> i32 {
    let ptr: *const i32 = &raw const input;
    // SAFETY: `ptr` was just created from the live, aligned, initialized local
    // parameter `input` in this stack frame.
    let value = unsafe { *ptr };
    value + delta
}
