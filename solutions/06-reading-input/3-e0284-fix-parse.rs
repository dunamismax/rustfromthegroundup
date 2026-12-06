//! # Exercise 3: Fix Ambiguous `.parse()` (`E0284`)
//!
//! This starter fails to compile with error `E0284` because `rustc` cannot tell
//! which type `.parse()` should produce. Run
//! `cargo check -p x06-3-e0284-fix-parse`, read the error message, and add the
//! turbofish `::<i32>()` so `is_valid_integer` compiles cleanly.

pub fn is_valid_integer(text: &str) -> bool {
    // Turbofish `::<i32>()` tells `.parse()` which concrete type to parse into.
    text.trim().parse::<i32>().is_ok()
}
