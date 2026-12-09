# Lesson 47: Threads

> **What you'll learn:** spawning operating-system threads with `std::thread::spawn`, waiting for results with `JoinHandle::join`, transferring ownership into threads with `move` closures, borrowing stack data safely across workers with `std::thread::scope`, and why borrowing a local variable inside `thread::spawn` fails with `E0373`.
>
> **Before you start:** [Lesson 14: Slices](14-slices.md), [Lesson 32: Closures](32-closures.md), and [Lesson 35: Lifetimes in Depth](35-lifetimes-in-depth.md).

Modern CPUs have multiple cores, and Rust lets you use all of them without
trading away memory safety. The same ownership and borrowing rules you learned
in Parts 2 and 4 prevent dangling pointers and data races across threads at
compile time. (If you came from the C course, you will see this theme again in
[Lesson 30 of C From The Ground Up](https://cfromthegroundup.com/lessons/30-multithreaded-file-analyzer):
where C's `pthread_create` passes raw `void *` pointers and trusts you not to
outlive the stack frame, Rust checks thread lifetimes with the compiler.)

## Spawning and Joining OS Threads

- **`std::thread::spawn`:** launches a new operating-system **thread** and
  returns a **join handle** (`std::thread::JoinHandle<T>`).
- **Collect handles before joining:** if you spawn a thread and call `.join()`
  inside the same loop iteration, each thread finishes before the next one
  starts. Store all handles in a `Vec`, then loop over them to `.join()` so the
  workers actually run in parallel.
- **`move` closures and `'static`:** `thread::spawn` requires the closure to be
  `'static` because the OS thread might outlive the function that spawned it.
  Adding `move` transfers owned values (`String`, `Vec<T>`) into the child
  thread.
- **Panics stay contained:** `.join()` returns `thread::Result<T>`. If a child
  thread panics, `.join()` returns `Err(...)` instead of taking down the parent
  unhandled.

## Borrowing Stack Data with `std::thread::scope`

Cloning data into every `thread::spawn` call works, but sometimes you want
threads to read or mutate slices that live on the caller's stack without
copying. A **scoped thread** created via `std::thread::scope(|scope| ...)` is
guaranteed to finish before `thread::scope` returns, so the compiler lifts the
`'static` requirement:

- Read-only workers can borrow `&[i64]` chunks with zero allocations.
- Mutating workers can borrow disjoint `&mut [i64]` chunks from `chunks_mut`,
  and the borrow checker verifies at compile time that no two threads ever
  touch the same element.

## When the compiler says no

Passing a closure to `thread::spawn` that borrows a local variable without
`move` is rejected at compile time:

```rust,noplayground
{{#include ../../lessons/47-threads/compile_fail/E0373-closure-may-outlive-value.rs}}
```

The compiler rejects this with error code
[`E0373`](https://doc.rust-lang.org/error_codes/E0373.html):

```text
{{#include ../../lessons/47-threads/compile_fail/E0373-closure-may-outlive-value.txt}}
```

Fix it by adding `move` before `||` so ownership of `numbers` moves into the
spawned thread, or by switching to `std::thread::scope` if the caller still
needs `numbers` after the thread finishes.

## Full Source

```rust,noplayground
{{#include ../../lessons/47-threads/src/main.rs}}
```

## Run It

```sh
cargo run -p l47-threads
```

You should see:

```text
Spawned greeting: Hello from worker thread, Ada!
Parallel squares: [1, 4, 9, 16, 25, 36, 49, 64]
Scoped parallel sum of 1..=100: 5050
Scoped in-place scale (*3): [3, 6, 9, 12, 15, 18]
Child panic caught by join(): true
```

Run the lesson's tests with:

```sh
cargo test -p l47-threads
```

## Check Yourself

<!-- course:quiz 47-threads -->

## Try It Yourself

### Exercise 1: Parallel Chunk Sum with `thread::scope`

Write `parallel_sum(numbers: &[i64], threads: usize) -> i64` using
`std::thread::scope` so that worker threads borrow chunks of `numbers`
directly without cloning into new vectors:
- Return `0` when `numbers` is empty.
- Clamp `threads` to `1..=numbers.len()` so passing `0` or more threads
  than elements still works cleanly without panicking.
- Split `numbers` into chunks of size `numbers.len().div_ceil(workers)`,
  sum each chunk on a scoped thread, and add the partial sums together.

<!-- course:exercise 47-threads/1-parallel-chunk-sum -->

### Exercise 2: In-Place Parallel Clamp with `chunks_mut`

Write `clamp_all_parallel(values: &mut [i64], low: i64, high: i64, threads: usize)`
using `std::thread::scope` and `chunks_mut`:
- Do nothing when `values` is empty.
- Clamp every element `*v` into the inclusive range `low..=high`
  (assume `low <= high`).
- Clamp `threads` to `1..=values.len()` and let each scoped worker mutate
  its own disjoint `&mut [i64]` chunk.

<!-- course:exercise 47-threads/2-scoped-in-place-clamp -->

### Exercise 3: Fix the Borrowed Thread Closure (`E0373`)

This starter does not compile because it triggers compiler error `E0373`.
Run `cargo check -p x47-3-e0373-fix-spawn-move`, read the compiler's
diagnostic, and fix `format_in_thread` so the crate compiles cleanly.

<!-- course:exercise 47-threads/3-e0373-fix-spawn-move -->
