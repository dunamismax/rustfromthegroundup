//! # Exercise 3: Preallocating a `Vec` with Zero Reallocations
//!
//! Implement `build_squares` so it preallocates a `Vec<u64>` with
//! `Vec::with_capacity(n)`, pushes `i * i` for `i` in `0..n`, tracks how many
//! times `vec.capacity()` changed during the push loop, and returns
//! `(vec, reallocations)` with `reallocations == 0`.

/// Builds `[0, 1, 4, ..., (n-1)^2]` and returns the vector plus the count of
/// capacity changes during the push loop.
pub fn build_squares(n: usize) -> (Vec<u64>, usize) {
    let mut vec = Vec::with_capacity(n);
    let mut prev_cap = vec.capacity();
    let mut reallocations = 0;

    for i in 0..n {
        let val = i as u64;
        vec.push(val * val);
        let cap = vec.capacity();
        if cap != prev_cap {
            reallocations += 1;
            prev_cap = cap;
        }
    }

    (vec, reallocations)
}
