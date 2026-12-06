//! # Lesson 1: Hello, World!
//!
//! Part 1: First Steps. First published 2026-12-06.
//!
//! Your first runnable Rust program: what `rustup`, Cargo, and the Rust
//! compiler do, how `fn main()` starts a program, how `println!` writes text
//! to the terminal, and how comments and tests work.
//!
//! Run it with: `cargo run -p l01-hello-world`

// --- LESSON START ---

// Welcome to your first Rust program!
//
// Read this file from top to bottom. Every line starting with `//` is a
// COMMENT: a note for human readers that the Rust compiler completely ignores.
// The `//!` lines at the very top of the file are documentation comments that
// describe the whole file.
//
// Before any Rust program can run, three tools work together:
//
// 1. RUSTUP installs and manages your Rust version. This repository pins its
//    Rust version in `rust-toolchain.toml`, so `rustup` automatically uses the
//    right version for you.
// 2. The COMPILER (`rustc`) reads your `.rs` source code, checks it for
//    mistakes, and translates it into machine code your computer can run. If
//    something is wrong, the compiler stops and explains how to fix it.
// 3. CARGO is Rust's build tool and package manager. Each lesson in this
//    course is a Cargo PACKAGE (a folder with a `Cargo.toml` file and source
//    code) that compiles into a CRATE (one compiled program or library).
//    Typing `cargo run -p l01-hello-world` asks Cargo to compile this package
//    and run the resulting program in one step.

// --- Part 1: Small Helper Functions ---
//
// A FUNCTION is a named block of code introduced with the keyword `fn`.
// Every lesson in this course keeps `main` short and puts the text or logic
// it teaches into small functions like the two below so that the tests at the
// bottom of the file can check them directly.
//
// Don't worry about `-> &'static str` yet! Lesson 4 teaches functions and
// return values properly, and Part 2 explains `&` and `'static`. For now,
// simply read `-> &'static str` as "this function hands back a fixed piece of
// text written in quotes".
//
// The text inside double quotes (`"Hello, World!"`) is a STRING LITERAL.
// Notice there is no semicolon `;` after `"Hello, World!"`: in Rust, leaving
// off the semicolon on the last line of a function returns that value.
fn greeting() -> &'static str {
    "Hello, World!"
}

// Inside a string literal, `\n` is an escape sequence for a NEWLINE character.
// It does not print a backslash or the letter `n`; instead, it tells the
// terminal to start a new line right there.
fn welcome_message() -> &'static str {
    "Welcome to Rust From The Ground Up!\nLet's write some Rust."
}

// --- Part 2: The Entry Point (`fn main`) ---
//
// Every executable Rust program must have a function named `main`. When you
// run the program, execution starts at the first line inside `main`'s curly
// braces `{` and ends at the closing `}`. The empty parentheses `()` mean
// `main` takes no inputs.
fn main() {
    // `println!` writes text to the terminal and automatically adds a NEWLINE
    // at the end.
    //
    // Notice the exclamation mark `!` at the end of `println!`. In Rust, `!`
    // tells you that `println!` is a MACRO, not an ordinary function. A macro
    // expands into Rust code while the compiler compiles your program (which
    // is how `println!` can check your format string at compile time).
    //
    // Inside the first string literal, `{}` is a placeholder: `println!`
    // replaces `{}` with the text returned by `greeting()`. The semicolon `;`
    // at the end finishes the STATEMENT.
    println!("{}", greeting());

    // Because `welcome_message()` contains a `\n` in the middle, this single
    // `println!` call prints two lines to the terminal.
    println!("{}", welcome_message());
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `rustup` installs Rust, `rustc` compiles it, and `cargo` builds, runs, and
//   tests packages (`cargo run -p l01-hello-world`).
// - Comments start with `//` (or `//!` at the top of a file) and are ignored
//   by the compiler.
// - Every runnable Rust program starts at `fn main() { ... }`.
// - `println!` ends with `!` because it is a macro; forgetting `!` causes a
//   compiler error (`E0423`).
// - A string literal lives in double quotes (`"..."`), and `\n` inserts a
//   newline inside it.
// - Tests live at the bottom of every lesson so `cargo test` checks what the
//   lesson promises.

// Every lesson ends with automated TESTS. Run them with:
//     cargo test -p l01-hello-world
//
// Lesson 39 explains testing in full. Until then, you only need two ideas:
// - `#[test]` marks a function that `cargo test` runs automatically.
// - `assert_eq!(left, right)` fails the test if `left` and `right` are not equal.
#[cfg(test)]
mod tests {
    use super::{greeting, welcome_message};

    #[test]
    fn greeting_matches_expected_text() {
        assert_eq!(greeting(), "Hello, World!");
    }

    #[test]
    fn welcome_message_has_two_lines() {
        assert_eq!(
            welcome_message(),
            "Welcome to Rust From The Ground Up!\nLet's write some Rust."
        );
    }
}
