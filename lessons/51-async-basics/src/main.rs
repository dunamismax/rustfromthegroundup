//! # Lesson 51: Async Basics
//!
//! Part 6: Fearless Concurrency. First published 2026-12-09.
//!
//! Learn how Rust's `Future`, `async`, and `.await` work on top of the `tokio`
//! async runtime, how to run futures concurrently with `tokio::join!` and
//! `tokio::select!`, how to guard waits with `tokio::time::timeout`, and when
//! to offload CPU-bound work with `spawn_blocking` (or plain threads).
//!
//! Run it with: `cargo run -p l51-async-basics`

use std::future::pending;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task;
use tokio::time::timeout;

// --- LESSON START ---

// Why async? OS threads (Lessons 47-50) are wonderful for CPU-bound work and
// small numbers of concurrent tasks, but each OS thread reserves a multi-megabyte
// stack and requires OS kernel scheduling. A network server handling 10,000 idle
// connections would waste gigabytes of memory using one OS thread per socket.
//
// Rust's `async fn` compiles into a tiny state machine implementing the
// `std::future::Future` trait -- a FUTURE.
//
// Crucial rule: Rust futures are LAZY. Calling an `async fn` does NOT start
// executing its body; it only constructs and returns the future value. Nothing
// runs until an ASYNC RUNTIME (here `tokio`, pinned in `Cargo.toml` -- see
// https://docs.rs/tokio) polls it via `.await` or `tokio::spawn`.
async fn compute_when_polled(started: Arc<AtomicBool>, value: i32) -> String {
    started.store(true, Ordering::SeqCst);
    format!("ready({value})")
}

// `tokio::join!` drives multiple futures concurrently inside the SAME task and
// waits until ALL of them finish, returning a tuple of their outputs.
//
// `tokio::task::yield_now().await` voluntarily hands control back to the
// runtime once, showing COOPERATIVE SCHEDULING: async tasks interleave at
// `.await` points without blocking an OS thread.
async fn fetch_metric(name: &str, percent: u8) -> String {
    task::yield_now().await;
    format!("{name}={percent}%")
}

async fn gather_metrics() -> (String, String) {
    tokio::join!(fetch_metric("cpu", 42), fetch_metric("mem", 68))
}

// `tokio::select!` races multiple futures concurrently and completes as soon
// as the FIRST branch finishes, automatically cancelling (dropping) the losing
// branches.
//
// Here we use two `tokio::sync::oneshot` channels: a spawned task sends a
// value on `fast_tx`, while `slow_tx` is held open without sending so the race
// is 100% deterministic (no sleeps!).
async fn race_two_channels() -> String {
    let (fast_tx, fast_rx) = oneshot::channel::<&'static str>();
    let (_slow_tx, slow_rx) = oneshot::channel::<&'static str>();

    let producer = tokio::spawn(async move {
        let _ = fast_tx.send("ping");
    });

    let winner = tokio::select! {
        res = fast_rx => {
            let msg = res.expect("fast_tx sent a message before dropping");
            format!("fast-channel ({msg:?})")
        }
        res = slow_rx => {
            let msg = res.unwrap_or("closed");
            format!("slow-channel ({msg:?})")
        }
    };

    producer.await.expect("producer task should not panic");
    winner
}

// Every real async wait should have a deadline. `tokio::time::timeout` wraps
// any future and cancels it with `Err(Elapsed)` if it does not finish in time.
// `std::future::pending::<()>()` is a standard-library future that never
// resolves, making timeout tests deterministic.
async fn demonstrate_timeout() -> bool {
    timeout(Duration::from_millis(10), pending::<()>())
        .await
        .is_err()
}

// `tokio::spawn` launches an independent async TASK onto the runtime's thread
// pool. Just like `std::thread::spawn`, a spawned task must be `Send + 'static`
// because the multi-threaded runtime may move it across worker threads at any
// `.await` point.
async fn sum_spawned_tasks(values: &[i64]) -> i64 {
    let mut handles = Vec::with_capacity(values.len());
    for &n in values {
        handles.push(tokio::spawn(async move {
            task::yield_now().await;
            n * n
        }));
    }

    let mut total = 0_i64;
    for handle in handles {
        total += handle.await.expect("spawned task should not panic");
    }
    total
}

// When should you use threads instead of async?
//
// Async shines for I/O-bound concurrency (sockets, HTTP requests, timers,
// channels) where tasks spend most of their time waiting. Pure CPU-bound loops
// never hit an `.await` point, so running heavy CPU math directly inside an
// `async fn` starves other tasks on that runtime thread!
//
// For CPU-bound work inside a Tokio program, hand the work to Tokio's
// dedicated blocking thread pool with `tokio::task::spawn_blocking` (or use
// plain OS threads from Lessons 47-50 when your whole program is CPU-bound).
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

async fn count_primes_blocking(limit: u64) -> usize {
    task::spawn_blocking(move || (2..=limit).filter(|&n| is_prime(n)).count())
        .await
        .expect("blocking prime task should not panic")
}

// `#[tokio::main]` wraps `async fn main()` in a synchronous `fn main()` that
// builds Tokio's multi-threaded runtime and calls `block_on(...)` on our body.
#[tokio::main]
async fn main() {
    let started = Arc::new(AtomicBool::new(false));
    let fut = compute_when_polled(Arc::clone(&started), 7);
    assert!(
        !started.load(Ordering::SeqCst),
        "calling an async fn must not run its body before .await"
    );
    let lazy_result = fut.await;
    assert!(started.load(Ordering::SeqCst));
    println!("Lazy future check: created without running, then awaited -> {lazy_result}");

    let metrics = gather_metrics().await;
    println!("tokio::join! results: {metrics:?}");

    let winner = race_two_channels().await;
    println!("tokio::select! winner: {winner}");

    let timed_out = demonstrate_timeout().await;
    println!("Timeout on pending future returned Err: {timed_out}");

    let task_sum = sum_spawned_tasks(&[1, 2, 3, 4, 5, 6, 7]).await;
    let primes = count_primes_blocking(100).await;
    println!("Spawned tasks sum: {task_sum}; blocking CPU primes <= 100: {primes}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. An `async fn` returns a lazy `Future` that does nothing until `.await`ed
//    or spawned onto an async runtime like `tokio`.
// 2. `tokio::join!` runs multiple futures concurrently and waits for all of
//    them; `tokio::select!` returns the first to complete and cancels the rest.
// 3. Wrap waits in `tokio::time::timeout` so slow peers or stalled channels
//    never hang your program indefinitely.
// 4. Use async for I/O-bound concurrency and `tokio::task::spawn_blocking` (or
//    plain OS threads) for CPU-bound work so you never starve the runtime.

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_TIMEOUT: Duration = Duration::from_secs(5);

    #[tokio::test]
    async fn futures_are_lazy_until_awaited() {
        let started = Arc::new(AtomicBool::new(false));
        let fut = compute_when_polled(Arc::clone(&started), 99);
        assert!(!started.load(Ordering::SeqCst));
        let result = timeout(TEST_TIMEOUT, fut)
            .await
            .expect("should not time out");
        assert!(started.load(Ordering::SeqCst));
        assert_eq!(result, "ready(99)");
    }

    #[tokio::test]
    async fn join_collects_both_metrics() {
        let metrics = timeout(TEST_TIMEOUT, gather_metrics())
            .await
            .expect("join should finish within timeout");
        assert_eq!(metrics, ("cpu=42%".to_string(), "mem=68%".to_string()));
    }

    #[tokio::test]
    async fn select_picks_ready_channel_deterministically() {
        let winner = timeout(TEST_TIMEOUT, race_two_channels())
            .await
            .expect("select should finish within timeout");
        assert_eq!(winner, "fast-channel (\"ping\")");
    }

    #[tokio::test]
    async fn timeout_cancels_pending_future() {
        assert!(demonstrate_timeout().await);
    }

    #[tokio::test]
    async fn spawned_tasks_and_blocking_primes_return_exact_values() {
        let sum = timeout(TEST_TIMEOUT, sum_spawned_tasks(&[2, 3, 4]))
            .await
            .expect("tasks should finish within timeout");
        assert_eq!(sum, 29);

        let primes = timeout(TEST_TIMEOUT, count_primes_blocking(100))
            .await
            .expect("blocking task should finish within timeout");
        assert_eq!(primes, 25);
    }
}
