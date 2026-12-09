//! # Exercise 1: Copy Tuples and Clone Strings
//!
//! Implement two functions that contrast stack `Copy` with heap `.clone()`:
//! - `duplicate_pair(pair: (i32, i32)) -> ((i32, i32), (i32, i32))`: return
//!   two copies of `pair` in a nested tuple without calling `.clone()`.
//! - `fork_with_suffix(original: &str, suffix: &str) -> (String, String)`:
//!   build an owned `String` from `original`, clone it into a second owned
//!   `String`, append `suffix` to the clone only, and return both strings as
//!   `(original_owned, edited_clone)`.

pub fn duplicate_pair(pair: (i32, i32)) -> ((i32, i32), (i32, i32)) {
    // `(i32, i32)` is `Copy`, so using `pair` twice copies its bytes on the stack.
    (pair, pair)
}

pub fn fork_with_suffix(original: &str, suffix: &str) -> (String, String) {
    let base = String::from(original);
    // `.clone()` allocates a fresh heap buffer so mutating `edited` leaves `base` intact.
    let mut edited = base.clone();
    edited.push_str(suffix);
    (base, edited)
}
