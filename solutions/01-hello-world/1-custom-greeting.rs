//! # Exercise 1: Custom Greeting
//!
//! Replace `todo!()` inside `greeting` so that it returns `"Hello, Rust!"`.
//! Do not put a semicolon after the string literal.

pub fn greeting() -> &'static str {
    // Omitting the trailing semicolon returns this string literal from the
    // function. Adding a `;` would turn it into a statement that evaluates to
    // nothing (`()`), which Lesson 4 explains in full.
    "Hello, Rust!"
}
