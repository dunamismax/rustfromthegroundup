# Lesson 51: Async Basics

> **What you'll learn:** what `Future`, `async`, and `.await` mean in Rust, why futures are lazy until polled by an async runtime (`tokio`), running futures concurrently with `tokio::join!`, `tokio::select!`, and `tokio::spawn`, guarding waits with `tokio::time::timeout`, and when to choose threads or `spawn_blocking` instead of async.
>
> **Before you start:** [Lesson 40: Error Types](40-error-types.md), [Lesson 48: Channels](48-channels.md), and [Lesson 50: Send and Sync](50-send-and-sync.md).

OS threads are ideal for CPU-heavy parallelism, but each OS thread carries its
own multi-megabyte stack and kernel scheduling cost. When a program waits on
thousands of network sockets, timers, or channels at once, **async/await** lets
you multiplex thousands of lightweight **tasks** onto a handful of OS threads.

## Futures Are Lazy; Tokio Drives Them

- **`Future`:** An `async fn` does not run when you call it -- it returns a
  compiler-generated state machine implementing `std::future::Future`. Nothing
  executes until `.await` or a runtime polls it.
- **The `tokio` runtime:** Rust's standard library defines the `Future` trait
  and `async`/`await` syntax, while the runtime lives in crates on crates.io.
  In Parts 6-8 we use [`tokio`](https://docs.rs/tokio) (pinned in our workspace
  `Cargo.toml` with explicit features: `rt`, `rt-multi-thread`, `macros`,
  `net`, `io-util`, `sync`, and `time`).
- **`#[tokio::main]`:** Rewrites `async fn main()` into a regular `fn main()`
  that starts the Tokio runtime and runs your top-level future to completion.

## Concurrency Combinators and When to Use Threads

| Construct | What it does |
| --- | --- |
| `tokio::join!(a, b)` | Runs `a` and `b` concurrently in the same task and waits for **both** |
| `tokio::select! { ... }` | Races multiple futures and returns the **first** ready branch, cancelling the rest |
| `tokio::time::timeout(d, f)` | Fails with `Err(Elapsed)` if `f` does not complete within `d` |
| `tokio::spawn(async move { ... })` | Runs an independent `Send + 'static` task on the runtime's thread pool |
| `tokio::task::spawn_blocking(\|\| ...)` | Offloads blocking or heavy CPU work onto dedicated OS threads so async workers stay responsive |

**Rule of thumb:** use async for **I/O-bound** concurrency (many sockets, HTTP
clients, chat servers); use OS threads (Lessons 47-50) or `spawn_blocking` for
**CPU-bound** computation.

## Full Source

```rust,noplayground
{{#include ../../lessons/51-async-basics/src/main.rs}}
```

## Run It

```sh
cargo run -p l51-async-basics
```

You should see:

```text
Lazy future check: created without running, then awaited -> ready(7)
tokio::join! results: ("cpu=42%", "mem=68%")
tokio::select! winner: fast-channel ("ping")
Timeout on pending future returned Err: true
Spawned tasks sum: 140; blocking CPU primes <= 100: 25
```

Run the lesson's tests with:

```sh
cargo test -p l51-async-basics
```

## Check Yourself

<!-- course:quiz 51-async-basics -->

## Try It Yourself

### Exercise 1: Spawn and Join Async Tasks

Write `pub async fn sum_squares_tasks(inputs: Vec<i64>) -> i64`:
- Spawn one `tokio::spawn` task per element `x` in `inputs` that computes
  `x * x`.
- Collect all `JoinHandle`s first so tasks run concurrently, then `.await`
  every handle and return the total sum (returning `0` for empty input).

<!-- course:exercise 51-async-basics/1-join-concurrent-tasks -->

### Exercise 2: Cancellable Receiver Loop with `tokio::select!`

Write `pub async fn collect_until_cancel(mut rx: tokio::sync::mpsc::Receiver<String>, mut cancel: tokio::sync::oneshot::Receiver<()>) -> Vec<String>`:
- Loop using `tokio::select!` (`biased;` with `&mut cancel` checked first)
  to collect items from `rx.recv()` into a `Vec<String>`.
- Stop immediately and return everything collected so far when `cancel`
  resolves (whether `Ok(())` or `Err(_)`) OR when `rx.recv()` returns `None`.

<!-- course:exercise 51-async-basics/2-select-with-cancel -->

### Exercise 3: Offloading CPU Work with `spawn_blocking`

Write `pub async fn count_primes_async(limit: u64) -> usize`:
- Count how many prime numbers exist in `2..=limit` (return `0` if
  `limit < 2`).
- Run the CPU-bound prime loop inside `tokio::task::spawn_blocking` so it
  never blocks Tokio's async worker threads, and `.await` its result.

<!-- course:exercise 51-async-basics/3-offload-cpu-blocking -->
