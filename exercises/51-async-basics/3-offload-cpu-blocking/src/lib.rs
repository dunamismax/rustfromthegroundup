//! # Exercise 3: Offloading CPU Work with `spawn_blocking`
//!
//! Write `pub async fn count_primes_async(limit: u64) -> usize`:
//! - Count how many prime numbers exist in `2..=limit` (return `0` if
//!   `limit < 2`).
//! - Run the CPU-bound prime loop inside `tokio::task::spawn_blocking` so it
//!   never blocks Tokio's async worker threads, and `.await` its result.

pub async fn count_primes_async(limit: u64) -> usize {
    let _ = limit;
    todo!()
}
