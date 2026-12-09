//! # Exercise 2: Mutating In Place and Sorting a Copy
//!
//! Implement two functions:
//! - `scale_in_place(values: &mut [i32], factor: i32)`: multiply every element
//!   in `values` by `factor` in place.
//! - `sorted_copy(values: &[i32]) -> Vec<i32>`: build a new `Vec<i32>` with
//!   the same elements as `values`, sort it in ascending order, and return it
//!   without modifying the caller's slice.

pub fn scale_in_place(values: &mut [i32], factor: i32) {
    let _ = (values, factor);
    todo!()
}

pub fn sorted_copy(values: &[i32]) -> Vec<i32> {
    let _ = values;
    todo!()
}
