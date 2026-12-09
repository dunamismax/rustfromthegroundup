//! # Exercise 2: Drop Order and Cloning Out of a Reference
//!
//! Implement two functions:
//! - `describe_drop_order(first: &str, second: &str) -> String`: given the
//!   names of two local variables declared in order (`first`, then `second`)
//!   inside the same scope, return `format!("drop {second}, then {first}")`.
//! - `clone_entry_name(entry: &(String, i32), suffix: &str) -> String`: clone
//!   the `String` in `entry.0` (avoiding `E0507`), append `suffix` to the
//!   clone, and return it.

pub fn describe_drop_order(first: &str, second: &str) -> String {
    let _ = first;
    let _ = second;
    todo!()
}

pub fn clone_entry_name(entry: &(String, i32), suffix: &str) -> String {
    let _ = entry;
    let _ = suffix;
    todo!()
}
