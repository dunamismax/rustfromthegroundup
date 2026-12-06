//! # Exercise 3: Fix the Trailing Semicolon Trap (`E0308`)
//!
//! This starter fails to compile with error `E0308` because `triple` has a
//! stray semicolon on its final line. Run
//! `cargo check -p x04-3-e0308-trailing-semicolon`, read the compiler's help
//! message, and fix the function so it returns `n * 3`.

pub fn triple(n: i32) -> i32 {
    // Removing `;` turns the statement (`()`) back into an `i32` expression.
    n * 3
}
