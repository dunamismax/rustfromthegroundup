//! # Exercise 1: Generic Functions
//!
//! Implement two generic functions:
//! - `last_item<T>(items: &[T]) -> Option<&T>`: return a reference to the last
//!   element of `items`, or `None` if the slice is empty.
//! - `swap_tuple<A, B>(pair: (A, B)) -> (B, A)`: return a tuple with the two
//!   elements swapped, working even when `A` and `B` are different types.

pub fn last_item<T>(items: &[T]) -> Option<&T> {
    let _ = items;
    todo!()
}

pub fn swap_tuple<A, B>(pair: (A, B)) -> (B, A) {
    let _ = pair;
    todo!()
}
