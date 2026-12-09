//! # Exercise 1: Build a Greeting
//!
//! Implement `build_greeting`: return a `String` containing `"Hello, <name>!"`
//! when `excited` is `true`, or `"Hello, <name>."` when `excited` is `false`.
//! Use `format!` or build a `String` with `push_str` and `push`.

pub fn build_greeting(name: &str, excited: bool) -> String {
    // Choose the ending punctuation with an `if` expression, then format once.
    let ending = if excited { '!' } else { '.' };
    format!("Hello, {name}{ending}")
}
