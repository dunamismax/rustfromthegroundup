//! # Exercise 3: Preallocating a `Vec` with Zero Reallocations
//!
//! Implement `build_squares` so it preallocates a `Vec<u64>` with
//! `Vec::with_capacity(n)`, pushes `i * i` for `i` in `0..n`, tracks how many
//! times `vec.capacity()` changed during the push loop, and returns
//! `(vec, reallocations)` with `reallocations == 0`.

/// Builds `[0, 1, 4, ..., (n-1)^2]` and returns the vector plus the count of
/// capacity changes during the push loop.
pub fn build_squares(_n: usize) -> (Vec<u64>, usize) {
    todo!("preallocate with Vec::with_capacity(n) and track capacity changes")
}
