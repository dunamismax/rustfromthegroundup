//! # Exercise 3: Returning `move` Closures
//!
//! Implement two factory functions that return `impl Fn(...)` closures using
//! `move` so the returned closure owns its captured data:
//! - `make_multiplier(factor: i32) -> impl Fn(i32) -> i32`: return a closure
//!   that multiplies its input by `factor`.
//! - `make_greeter(prefix: String) -> impl Fn(&str) -> String`: return a
//!   closure that takes `name: &str` and returns `format!("{prefix}, {name}!")`.

pub fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    let _ = factor;
    move |x| {
        let _ = x;
        todo!()
    }
}

pub fn make_greeter(prefix: String) -> impl Fn(&str) -> String {
    let _ = prefix;
    move |name| {
        let _ = name;
        todo!()
    }
}
