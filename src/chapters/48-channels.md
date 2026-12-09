# Lesson 48: Channels

> **What you'll learn:** passing owned data between threads with `std::sync::mpsc::channel`, fanning in multiple producers by cloning `Sender`, preventing hangs by dropping unused senders, applying backpressure with bounded `sync_channel`, and building a fixed-size worker pool.
>
> **Before you start:** [Lesson 11: Ownership and Moves](11-ownership-and-moves.md) and [Lesson 47: Threads](47-threads.md).

One of the cleanest ways to coordinate threads is **message passing**: instead
of sharing mutable memory, threads send owned values through a **channel**.
Rust's ownership rules guarantee that once you send a `String` or `Vec` down a
channel, the sending thread can never touch it again.

## `mpsc`: Multiple Producers, Single Consumer

- **`mpsc::channel()`:** returns a `(Sender<T>, Receiver<T>)` pair. You can
  `.clone()` the `Sender` for each producer thread, while one `Receiver` owns
  the reading end.
- **Always drop unused senders:** a channel closes (so `for msg in rx` finishes
  or `recv_timeout` returns `Disconnected`) only when *every* `Sender` has been
  dropped. In a fan-in loop where you clone `tx` for each worker, forgetting
  `drop(tx)` on the parent's original sender causes the receiver to wait
  forever.
- **Use `recv_timeout` in tests and tools:** waiting with a bounded timeout
  turns a forgotten `drop(tx)` into a clear error instead of a silent hang.
- **Bounded channels (`mpsc::sync_channel(bound)`):** cap how many unread
  messages sit in memory. Once the queue hits `bound`, `send` blocks until the
  consumer drains an item, providing natural backpressure.

## Fixed-Size Worker Pools

Spawning a brand-new OS thread for every tiny task wastes resources. A **worker
pool** starts a fixed number of long-lived worker threads once, dispatches jobs
into their inboxes, and collects outputs over a shared `mpsc` result channel.
Dropping the job senders closes every inbox, letting workers finish queued work
and exit cleanly before `join()`.

## Full Source

```rust,noplayground
{{#include ../../lessons/48-channels/src/main.rs}}
```

## Run It

```sh
cargo run -p l48-channels
```

You should see:

```text
Single producer delivered: parcel-42
Fan-in sums by producer: [(0, 6), (1, 15), (2, 24)]
Bounded channel output: [10, 20, 30, 40, 50]
Worker pool results: [(0, 1), (1, 4), (2, 9), (3, 16), (4, 25), (5, 36)]
Send after receiver dropped returned Err: true
```

Run the lesson's tests with:

```sh
cargo test -p l48-channels
```

## Check Yourself

<!-- course:quiz 48-channels -->

## Try It Yourself

### Exercise 1: Fan-In Word Counts with `mpsc`

Write `count_words_parallel(documents: Vec<String>) -> Vec<(usize, usize)>`:
- Spawn one thread per document, sending `(doc_index, word_count)` over a
  cloned `std::sync::mpsc::Sender` (count words with `split_whitespace().count()`).
- Drop the original `Sender` so the channel closes when all threads finish.
- Collect every result (using `recv_timeout` so a bug never hangs) and sort
  the returned vector by `doc_index`.

<!-- course:exercise 48-channels/1-fan-in-word-counts -->

### Exercise 2: Two-Stage Bounded Channel Pipeline

Write `transform_pipeline(values: Vec<i64>) -> Vec<i64>` using two worker
threads connected by bounded `std::sync::mpsc::sync_channel(4)` channels:
- Stage 1 multiplies each value by `2` and sends it to Stage 2.
- Stage 2 keeps only values that are `>= 10` and sends them to the caller.
- The caller collects all outputs (using `recv_timeout`), joins both worker
  threads, and returns the preserved-order results.

<!-- course:exercise 48-channels/2-two-stage-pipeline -->

### Exercise 3: Fixed-Size Channel Worker Pool

Write `cube_in_pool(inputs: &[i64], workers: usize) -> Vec<(usize, i64)>`:
- Return an empty vector when `inputs` is empty.
- Clamp `workers` to `1..=inputs.len()`.
- Start `workers` long-lived threads, each receiving `(index, value)` jobs
  from its own `mpsc` inbox and sending `(index, value * value * value)`
  back over a shared cloned result `Sender`.
- Dispatch jobs round-robin, close every job inbox to shut workers down
  cleanly, collect all results with `recv_timeout`, join all threads, and
  return the pairs sorted by `index`.

<!-- course:exercise 48-channels/3-channel-worker-pool -->
