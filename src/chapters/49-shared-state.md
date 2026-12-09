# Lesson 49: Shared State

> **What you'll learn:** sharing ownership across threads with `Arc<T>`, protecting mutable state with `Mutex<T>` and `RwLock<T>`, lock-free counters with `AtomicUsize`, why sending `Rc<T>` across threads fails with `E0277`, and preventing deadlocks with consistent lock ordering.
>
> **Before you start:** [Lesson 36: Smart Pointers](36-smart-pointers.md) and [Lesson 47: Threads](47-threads.md).

Message passing with channels (Lesson 48) is great when data flows cleanly from
producer to consumer. When multiple threads genuinely need to inspect or update
the same in-memory state, Rust gives you synchronization primitives whose types
enforce safe locking at compile time.

## `Arc`, `Mutex`, `RwLock`, and Atomics

| Tool | Use it when | Key rule |
| --- | --- | --- |
| `Arc<T>` | Multiple threads share ownership of immutable data (or a lock) | Thread-safe cousin of `Rc<T>` using atomic reference counts |
| `Mutex<T>` | Threads share mutable access to `T` | Owns `T` inside; `.lock()` returns a guard that unlocks on `Drop` |
| `RwLock<T>` | Reads far outnumber writes | Many `.read()` guards at once, OR one exclusive `.write()` guard |
| `AtomicUsize` / `AtomicBool` | Simple counters or flags | Lock-free hardware operations with an explicit memory `Ordering` |

## Preventing Deadlocks

Rust's type system prevents data races, but it **cannot prevent deadlocks**.
If Thread 1 locks `A` then waits for `B` while Thread 2 locks `B` then waits
for `A`, both threads block forever. Prevent deadlocks with three habits:

1. **Keep lock guards short:** acquire the lock, do minimal work, and drop the
   guard before doing I/O or acquiring another lock.
2. **Establish a total lock order:** whenever a function must hold two locks at
   once (such as transferring money between two accounts), always lock the
   resource with the smaller ID first so a cycle can never form.
3. **Prefer channels or atomics** when you do not actually need a lock.

## When the compiler says no

Trying to move an `Rc<T>` into `thread::spawn` is rejected at compile time
because `Rc<T>` uses a non-atomic reference count and is not `Send`:

```rust,noplayground
{{#include ../../lessons/49-shared-state/compile_fail/E0277-rc-not-send.rs}}
```

The compiler rejects this with error code
[`E0277`](https://doc.rust-lang.org/error_codes/E0277.html):

```text
{{#include ../../lessons/49-shared-state/compile_fail/E0277-rc-not-send.txt}}
```

Fix it by replacing `std::rc::Rc` with `std::sync::Arc`.

## Full Source

```rust,noplayground
{{#include ../../lessons/49-shared-state/src/main.rs}}
```

## Run It

```sh
cargo run -p l49-shared-state
```

You should see:

```text
Arc<Mutex<usize>> total (4 x 250): 1000
RwLock readers saw initial values: ["42", "42", "42"]; updated port: 8080
AtomicUsize total (4 x 250): 1000
Deadlock-free transfers conserved total: 2000 == 2000 (accounts: [1000, 1000])
```

Run the lesson's tests with:

```sh
cargo test -p l49-shared-state
```

## Check Yourself

<!-- course:quiz 49-shared-state -->

## Try It Yourself

### Exercise 1: Parallel Byte Histogram with `Arc<Mutex<_>>`

Write `count_bytes_parallel(chunks: Vec<Vec<u8>>) -> [usize; 256]`:
- Share a single `Arc<Mutex<[usize; 256]>>` across one spawned thread per
  chunk.
- Compute a local `[usize; 256]` count inside each thread first, then lock
  the shared mutex once to add the local counts in.
- Join every thread and return the final `[usize; 256]` histogram.

<!-- course:exercise 49-shared-state/1-arc-mutex-histogram -->

### Exercise 2: Deadlock-Free Parallel Account Transfers

Write `run_transfers(initial_balances: &[u64], transfers: &[(usize, usize, u64)]) -> Vec<u64>`:
- Wrap each initial balance in its own `Mutex<u64>` inside a shared `Arc<Vec<Mutex<u64>>>`.
- Run each `(from, to, amount)` transfer in parallel across threads (for
  example with `thread::scope` or chunked worker threads).
- Always acquire the smaller account index's lock first so opposite-direction
  transfers can never deadlock.
- Ignore self-transfers (`from == to`), out-of-bounds indices, and transfers
  where the source balance is smaller than `amount`.
- Return the final balances in account order.

<!-- course:exercise 49-shared-state/2-ordered-lock-transfer -->

### Exercise 3: Fix Non-Thread-Safe `Rc` (`E0277`)

This starter does not compile because it triggers compiler error `E0277`.
Run `cargo check -p x49-3-e0277-fix-rc-to-arc`, read the compiler's
diagnostic, and switch from `Rc` to the thread-safe reference-counted
smart pointer so the crate compiles cleanly.

<!-- course:exercise 49-shared-state/3-e0277-fix-rc-to-arc -->
