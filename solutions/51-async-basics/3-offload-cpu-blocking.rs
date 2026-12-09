//! # Exercise 3: Offloading CPU Work with `spawn_blocking`
//!
//! Write `pub async fn count_primes_async(limit: u64) -> usize`:
//! - Count how many prime numbers exist in `2..=limit` (return `0` if
//!   `limit < 2`).
//! - Run the CPU-bound prime loop inside `tokio::task::spawn_blocking` so it
//!   never blocks Tokio's async worker threads, and `.await` its result.

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2_u64;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

pub async fn count_primes_async(limit: u64) -> usize {
    if limit < 2 {
        return 0;
    }
    // Offload the CPU-bound loop onto Tokio's dedicated blocking pool.
    tokio::task::spawn_blocking(move || (2..=limit).filter(|&n| is_prime(n)).count())
        .await
        .expect("blocking prime task should not panic")
}
