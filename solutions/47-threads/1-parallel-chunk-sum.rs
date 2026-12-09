//! # Exercise 1: Parallel Chunk Sum with `thread::scope`
//!
//! Write `parallel_sum(numbers: &[i64], threads: usize) -> i64` using
//! `std::thread::scope` so that worker threads borrow chunks of `numbers`
//! directly without cloning into new vectors:
//! - Return `0` when `numbers` is empty.
//! - Clamp `threads` to `1..=numbers.len()` so passing `0` or more threads
//!   than elements still works cleanly without panicking.
//! - Split `numbers` into chunks of size `numbers.len().div_ceil(workers)`,
//!   sum each chunk on a scoped thread, and add the partial sums together.

use std::thread;

#[must_use]
pub fn parallel_sum(numbers: &[i64], threads: usize) -> i64 {
    if numbers.is_empty() {
        return 0;
    }

    // Clamping prevents division by zero when `threads == 0` and avoids
    // spawning idle threads when `threads > numbers.len()`.
    let workers = threads.clamp(1, numbers.len());
    let chunk_size = numbers.len().div_ceil(workers);

    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for chunk in numbers.chunks(chunk_size) {
            handles.push(scope.spawn(move || chunk.iter().sum::<i64>()));
        }

        // Collect all handles first so workers run concurrently, then join.
        let mut total = 0_i64;
        for handle in handles {
            total += handle.join().expect("chunk sum thread cannot panic");
        }
        total
    })
}
