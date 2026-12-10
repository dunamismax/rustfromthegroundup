//! # Exercise 1: Idiomatic Slice Statistics
//!
//! Implement `sum_positive_evens` and `has_any_negative` on `&[i32]` without
//! manual index loops, redundant `.cloned()`, or `&Vec<i32>` parameters.
//! `sum_positive_evens` returns the sum of all strictly positive even values
//! (`n > 0 && n % 2 == 0`); `has_any_negative` returns `true` if any element
//! is less than `0`.

#[must_use]
pub fn sum_positive_evens(_values: &[i32]) -> i32 {
    todo!("sum all strictly positive even values using an idiomatic iterator chain")
}

#[must_use]
pub fn has_any_negative(_values: &[i32]) -> bool {
    todo!("return true if any element is less than zero")
}
