//! # Exercise 1: Returning `Option` Instead of Panicking
//!
//! Implement two functions:
//! - `find_first_even(numbers: &[i32]) -> Option<i32>`: return `Some(n)` for
//!   the first even number in `numbers`, or `None` if there are none.
//! - `safe_divide(numerator: i32, denominator: i32) -> Option<i32>`: return
//!   `None` when `denominator == 0`, otherwise `Some(numerator / denominator)`.

pub fn find_first_even(numbers: &[i32]) -> Option<i32> {
    let _ = numbers;
    todo!()
}

pub fn safe_divide(numerator: i32, denominator: i32) -> Option<i32> {
    let _ = (numerator, denominator);
    todo!()
}
