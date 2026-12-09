//! # Exercise 3: Returning `move` Closures
//!
//! Implement two factory functions that return `impl Fn(...)` closures using
//! `move` so the returned closure owns its captured data:
//! - `make_multiplier(factor: i32) -> impl Fn(i32) -> i32`: return a closure
//!   that multiplies its input by `factor`.
//! - `make_greeter(prefix: String) -> impl Fn(&str) -> String`: return a
//!   closure that takes `name: &str` and returns `format!("{prefix}, {name}!")`.

pub fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

pub fn make_greeter(prefix: String) -> impl Fn(&str) -> String {
    // `move` transfers ownership of `prefix` into the closure so it does not
    // dangle after `make_greeter` returns, while formatting only borrows it
    // immutably (`&prefix`), so the closure still implements `Fn`.
    move |name| format!("{prefix}, {name}!")
}
