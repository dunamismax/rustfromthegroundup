# Lesson 50: `Send` and `Sync`

> **What you'll learn:** what the `Send` and `Sync` marker traits promise, why the compiler implements them automatically as auto traits, why `RefCell<T>` is `Send` but not `Sync`, how to write compile-time concurrency assertions, and how to build a parallel work-stealing file analyzer.
>
> **Before you start:** [Lesson 42: Files and I/O](42-files-and-io.md) and [Lesson 49: Shared State](49-shared-state.md).

Rust's concurrency safety is not magic built into `thread::spawn` or `Arc` --
it lives in two tiny **marker traits** in `std::marker`: **`Send`** and
**`Sync`**. In this lesson you learn exactly what those two traits guarantee
and put them to work in a multithreaded file analyzer. (If you came from the C
course, compare this with
[Lesson 30 of C From The Ground Up](https://cfromthegroundup.com/lessons/30-multithreaded-file-analyzer):
instead of manually verifying that every pointer handed to a worker thread is
thread-safe, `rustc` checks `Send` and `Sync` across every field of your types
at compile time.)

## `Send`, `Sync`, and Auto Traits

- **`Send`:** Ownership of `T` can be transferred safely to another thread.
  Most types (`i32`, `String`, `Vec<T>`, `Mutex<T>`, `AtomicUsize`, even
  `RefCell<T>`) are `Send`. `Rc<T>` is **not** `Send` because dropping clones
  on two threads would race on its non-atomic reference count.
- **`Sync`:** A shared reference `&T` can be safely accessed from multiple
  threads simultaneously. Formally, `T: Sync` if and only if `&T: Send`.
  `RefCell<T>` is **not** `Sync`, which is why `Arc<RefCell<T>>` fails to
  compile across threads (`Arc<T>` requires `T: Send + Sync`). `Mutex<T>`,
  `RwLock<T>`, and `AtomicUsize` **are** `Sync`.
- **Auto traits:** The compiler implements `Send` and `Sync` automatically for
  any struct or enum whose fields all implement them. Adding a single `Rc` or
  `RefCell` field automatically opts your struct out -- no manual boilerplate
  required.
- **Compile-time checks:** Writing `fn assert_send_and_sync<T: Send + Sync>() {}`
  and calling it in tests locks in a type's thread-safety contract forever.

## Parallel Work-Stealing File Analyzer

Rather than dividing files into static chunks (where one giant file might keep
one worker busy while others sit idle), the analyzer shares an `AtomicUsize`
index cursor across scoped worker threads. Each worker calls
`cursor.fetch_add(1, Ordering::Relaxed)` to grab the next file index until all
files are processed, pushes `(index, Result<FileStats, String>)` into a
`Mutex<Vec<_>>`, and sorts results by original index for deterministic output.

## Full Source

```rust,noplayground
{{#include ../../lessons/50-send-and-sync/src/main.rs}}
```

## Run It

```sh
cargo run -p l50-send-and-sync -- lessons/50-send-and-sync/samples/alpha.txt lessons/50-send-and-sync/samples/beta.txt lessons/50-send-and-sync/samples/gamma.txt
```

You should see:

```text
Marker checks passed: FileStats, Arc<FileStats>, AtomicUsize, and Mutex<Vec<FileStats>> are Send + Sync.
alpha.txt: 2 lines, 11 words, 60 bytes
beta.txt: 3 lines, 12 words, 90 bytes
gamma.txt: 1 lines, 4 words, 37 bytes
Total (3 files): 6 lines, 27 words, 187 bytes
```

Run the lesson's tests with:

```sh
cargo test -p l50-send-and-sync
```

## Check Yourself

<!-- course:quiz 50-send-and-sync -->

## Try It Yourself

### Exercise 1: Building `Send + Sync` Concurrent Helpers

Implement `ThreadSafeCounter` and `SharedLog` so both are `Send + Sync`:
- `ThreadSafeCounter`: wraps an `AtomicUsize`, with `new(start: usize)`,
  `increment(&self) -> usize` (returns the new value after adding 1), and
  `value(&self) -> usize`.
- `SharedLog`: wraps an `Arc<Mutex<Vec<String>>>` and derives `Clone`, with
  `new()`, `push(&self, entry: String)`, and `snapshot(&self) -> Vec<String>`.

<!-- course:exercise 50-send-and-sync/1-send-sync-types -->

### Exercise 2: Work-Stealing Parallel Text Analyzer

Write `analyze_texts_parallel(texts: &[&str], workers: usize) -> Vec<TextStats>`:
- Return an empty vector when `texts` is empty.
- Use `std::thread::scope`, an `AtomicUsize` work-stealing cursor, and a
  `Mutex<Vec<TextStats>>` so `workers` (clamped to `1..=texts.len()`) pull
  the next unanalyzed text index until all texts are done.
- For each text at `index`, compute `lines` (`text.lines().count()`),
  `words` (`text.split_whitespace().count()`), and `bytes` (`text.len()`).
- Sort the returned vector by `index`.

<!-- course:exercise 50-send-and-sync/2-work-stealing-text-stats -->

### Exercise 3: Fix Non-`Sync` `RefCell` Inside `Arc` (`E0277`)

This starter does not compile because it triggers compiler error `E0277`.
Run `cargo check -p x50-3-e0277-fix-refcell-not-sync`, read why `RefCell`
cannot be shared inside an `Arc` across threads, and replace `RefCell` with
the thread-safe interior-mutability lock so the crate compiles cleanly.

<!-- course:exercise 50-send-and-sync/3-e0277-fix-refcell-not-sync -->
