//! # Exercise 1: Idiomatic Slice Statistics
//!
//! Implement `sum_positive_evens` and `has_any_negative` on `&[i32]` without
//! manual index loops, redundant `.cloned()`, or `&Vec<i32>` parameters.
//! `sum_positive_evens` returns the sum of all strictly positive even values
//! (`n > 0 && n % 2 == 0`); `has_any_negative` returns `true` if any element
//! is less than `0`.

#[must_use]
pub fn sum_positive_evens(values: &[i32]) -> i32 {
    // `.copied()` converts `&i32` to `i32` cheaply and satisfies
    // `clippy::cloned_instead_of_copied`, while `.filter().sum()` avoids a
    // manual `0..values.len()` range loop.
    values
        .iter()
        .copied()
        .filter(|n| *n > 0 && n % 2 == 0)
        .sum()
}

#[must_use]
pub fn has_any_negative(values: &[i32]) -> bool {
    // `.any(...)` short-circuits on the first negative element.
    values.iter().copied().any(|n| n < 0)
}
