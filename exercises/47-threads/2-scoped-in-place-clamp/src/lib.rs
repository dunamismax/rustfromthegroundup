//! # Exercise 2: In-Place Parallel Clamp with `chunks_mut`
//!
//! Write `clamp_all_parallel(values: &mut [i64], low: i64, high: i64, threads: usize)`
//! using `std::thread::scope` and `chunks_mut`:
//! - Do nothing when `values` is empty.
//! - Clamp every element `*v` into the inclusive range `low..=high`
//!   (assume `low <= high`).
//! - Clamp `threads` to `1..=values.len()` and let each scoped worker mutate
//!   its own disjoint `&mut [i64]` chunk.

pub fn clamp_all_parallel(values: &mut [i64], low: i64, high: i64, threads: usize) {
    let _ = (values, low, high, threads);
    todo!()
}
