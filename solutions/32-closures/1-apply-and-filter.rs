//! # Exercise 1: Higher-Order Functions With `Fn`
//!
//! Implement two functions that accept `Fn` closures:
//! - `map_i32<F: Fn(i32) -> i32>(values: &[i32], f: F) -> Vec<i32>`: apply `f`
//!   to every element of `values` and collect the results into a new `Vec<i32>`.
//! - `keep_if<F: Fn(i32) -> bool>(values: &[i32], predicate: F) -> Vec<i32>`:
//!   return a `Vec<i32>` containing only the elements for which `predicate(v)`
//!   returns `true`, preserving order.

pub fn map_i32<F: Fn(i32) -> i32>(values: &[i32], f: F) -> Vec<i32> {
    let mut out = Vec::new();
    for &value in values {
        out.push(f(value));
    }
    out
}

pub fn keep_if<F: Fn(i32) -> bool>(values: &[i32], predicate: F) -> Vec<i32> {
    let mut out = Vec::new();
    for &value in values {
        if predicate(value) {
            out.push(value);
        }
    }
    out
}
