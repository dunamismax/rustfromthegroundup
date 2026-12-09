//! # Exercise 3: Bounds-Checked Array Lookup
//!
//! Implement `bounded_lookup`: given a 5-element array `table`, an `index` of
//! type `usize`, and a `fallback` value, return `table[index]` when `index` is
//! inside the array bounds (`index < table.len()`) and `fallback` otherwise,
//! so the function never panics.

pub fn bounded_lookup(table: [i32; 5], index: usize, fallback: i32) -> i32 {
    // Checking `index < table.len()` guarantees `table[index]` cannot panic.
    if index < table.len() {
        table[index]
    } else {
        fallback
    }
}
