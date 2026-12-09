//! # Exercise 2: Sum and Clamp Array Slices
//!
//! Implement two functions that work on slices of ANY length:
//! - `sum_slice(values: &[i32]) -> i32`: return the sum of all numbers in
//!   `values`, or `0` if `values` is empty.
//! - `clamp_slice(values: &mut [i32], low: i32, high: i32)`: update every
//!   element in `values` in place so values below `low` become `low` and
//!   values above `high` become `high`.

pub fn sum_slice(values: &[i32]) -> i32 {
    let mut total = 0;
    for value in values {
        total += *value;
    }
    total
}

pub fn clamp_slice(values: &mut [i32], low: i32, high: i32) {
    for value in values {
        if *value < low {
            *value = low;
        } else if *value > high {
            *value = high;
        }
    }
}
