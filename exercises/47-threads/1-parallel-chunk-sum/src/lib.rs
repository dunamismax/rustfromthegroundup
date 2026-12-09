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

#[must_use]
pub fn parallel_sum(numbers: &[i64], threads: usize) -> i64 {
    let _ = (numbers, threads);
    todo!()
}
