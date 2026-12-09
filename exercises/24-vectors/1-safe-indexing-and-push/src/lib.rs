//! # Exercise 1: Building Vectors and Panic-Free Indexing
//!
//! Implement two functions:
//! - `evens_up_to(limit: u32) -> Vec<u32>`: build and return a `Vec<u32>`
//!   containing every even number from `0` through `limit` (inclusive), in
//!   ascending order.
//! - `get_or_default(values: &[i32], index: usize, default: i32) -> i32`:
//!   return the element at `index` using `.get(index)`, or `default` if
//!   `index` is out of bounds (never panic).

pub fn evens_up_to(limit: u32) -> Vec<u32> {
    let _ = limit;
    todo!()
}

pub fn get_or_default(values: &[i32], index: usize, default: i32) -> i32 {
    let _ = (values, index, default);
    todo!()
}
