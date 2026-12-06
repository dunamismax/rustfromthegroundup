//! # Exercise 2: Sum of Multiples
//!
//! Use a `for` loop over the inclusive range `1..=limit` to return the sum of
//! every integer from `1` through `limit` that is divisible by `3` or `5`.
//! Make sure numbers divisible by both (like `15`) are counted only once.

pub fn sum_multiples_of_3_or_5(limit: u32) -> u32 {
    let mut sum = 0;
    // `1..=limit` includes `limit` itself, and a single `||` condition avoids
    // adding multiples of 15 twice.
    for n in 1..=limit {
        if n % 3 == 0 || n % 5 == 0 {
            sum += n;
        }
    }
    sum
}
