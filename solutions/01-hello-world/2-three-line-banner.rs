//! # Exercise 2: Three-Line Banner
//!
//! Replace `todo!()` inside `banner` so that it returns a single string
//! literal containing three lines separated by `\n`: `"Rust"`,
//! `"From The Ground"`, and `"Up"` (with no trailing `\n` at the end).

pub fn banner() -> &'static str {
    // Each `\n` inserts a newline between words inside one string literal.
    // Leaving off a trailing `\n` avoids printing a blank line after "Up" when
    // someone passes `banner()` to `println!`.
    "Rust\nFrom The Ground\nUp"
}
