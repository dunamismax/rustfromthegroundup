//! # Exercise 3: Fix the Missing `!` (`E0423`)
//!
//! This starter does not compile because it triggers compiler error `E0423`.
//! Run `cargo check -p x01-3-e0423-fix-macro`, read the compiler's message,
//! and fix the line inside `announce` so the crate compiles cleanly.

pub fn announce() {
    // `println!` is a macro, not a function. Adding `!` tells the compiler to
    // invoke the `println!` macro instead of searching for a function named
    // `println`.
    println!("Ready to learn Rust!");
}
