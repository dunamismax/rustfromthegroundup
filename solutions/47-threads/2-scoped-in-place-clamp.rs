//! # Exercise 2: In-Place Parallel Clamp with `chunks_mut`
//!
//! Write `clamp_all_parallel(values: &mut [i64], low: i64, high: i64, threads: usize)`
//! using `std::thread::scope` and `chunks_mut`:
//! - Do nothing when `values` is empty.
//! - Clamp every element `*v` into the inclusive range `low..=high`
//!   (assume `low <= high`).
//! - Clamp `threads` to `1..=values.len()` and let each scoped worker mutate
//!   its own disjoint `&mut [i64]` chunk.

use std::thread;

pub fn clamp_all_parallel(values: &mut [i64], low: i64, high: i64, threads: usize) {
    if values.is_empty() {
        return;
    }

    let workers = threads.clamp(1, values.len());
    let chunk_size = values.len().div_ceil(workers);

    thread::scope(|scope| {
        // `chunks_mut` splits `&mut [i64]` into non-overlapping mutable slices,
        // so the borrow checker guarantees no two threads touch the same index.
        for chunk in values.chunks_mut(chunk_size) {
            scope.spawn(move || {
                for item in chunk {
                    *item = (*item).clamp(low, high);
                }
            });
        }
    });
}
