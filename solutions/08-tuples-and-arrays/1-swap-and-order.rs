//! # Exercise 1: Swap and Order a Tuple Pair
//!
//! Implement two functions on `(i32, i32)` tuples:
//! - `swap_pair(pair: (i32, i32)) -> (i32, i32)`: destructure `pair` and
//!   return its two values in reverse order.
//! - `order_pair(pair: (i32, i32)) -> (i32, i32)`: return `(smaller, larger)`
//!   so the first element is always less than or equal to the second.

pub fn swap_pair(pair: (i32, i32)) -> (i32, i32) {
    let (first, second) = pair;
    (second, first)
}

pub fn order_pair(pair: (i32, i32)) -> (i32, i32) {
    let (first, second) = pair;
    if first <= second {
        (first, second)
    } else {
        (second, first)
    }
}
