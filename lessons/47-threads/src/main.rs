//! # Lesson 47: Threads
//!
//! Part 6: Fearless Concurrency. First published 2026-12-09.
//!
//! Learn how Rust runs work across operating-system threads with
//! `std::thread::spawn`, collects return values with `JoinHandle::join`,
//! transfers ownership into threads with `move` closures, and borrows stack
//! data safely across workers using `std::thread::scope`.
//!
//! Run it with: `cargo run -p l47-threads`

use std::thread;

// --- LESSON START ---

// A THREAD is an independent path of execution scheduled by the operating
// system. Every Rust program starts with one main thread running `main()`.
//
// `std::thread::spawn` launches a new OS thread and returns a JOIN HANDLE
// (`thread::JoinHandle<T>`). Calling `.join()` waits until the child thread
// finishes and returns `thread::Result<T>`: `Ok(value)` if the thread returned
// normally, or `Err(payload)` if the thread panicked.
//
// Notice the `move` keyword on the closure: `thread::spawn` requires the
// closure to be `'static` (it cannot borrow short-lived local variables)
// because the OS might keep the child thread running after this function
// returns. `move` transfers ownership of `name` directly into the new thread.
fn spawn_and_join_greeting(name: String) -> String {
    let handle = thread::spawn(move || format!("Hello from worker thread, {name}!"));

    handle
        .join()
        .expect("worker thread only formats a String and cannot panic")
}

// Splitting work across multiple `thread::spawn` workers works cleanly when
// each thread receives an owned slice copy (`Vec<i64>`) and returns its own
// computed `Vec<i64>`. Collecting the `JoinHandle`s first and joining them
// in order guarantees all threads run concurrently AND the final result is
// completely deterministic.
//
// Never join immediately inside the spawn loop -- that would wait for thread 1
// to finish before even starting thread 2!
fn parallel_squares(values: &[i64], worker_count: usize) -> Vec<i64> {
    if values.is_empty() {
        return Vec::new();
    }

    let workers = worker_count.clamp(1, values.len());
    let chunk_size = values.len().div_ceil(workers);

    let mut handles = Vec::with_capacity(workers);
    for chunk in values.chunks(chunk_size) {
        // Because `thread::spawn` demands `'static`, we clone this chunk into
        // an owned `Vec<i64>` and move it into the worker thread.
        let owned_chunk = chunk.to_vec();
        let handle =
            thread::spawn(move || owned_chunk.into_iter().map(|n| n * n).collect::<Vec<i64>>());
        handles.push(handle);
    }

    let mut results = Vec::with_capacity(values.len());
    for handle in handles {
        let part = handle
            .join()
            .expect("squaring worker thread should not panic");
        results.extend(part);
    }
    results
}

// Cloning chunks into `Vec`s works, but what if you have a large slice on the
// stack and want threads to borrow it without copying?
//
// A SCOPED THREAD created inside `std::thread::scope(|s| ...)` is guaranteed
// by Rust to finish before `thread::scope` returns. Because the scope waits
// for every spawned thread automatically at the closing brace, scoped threads
// do NOT need `'static` and can safely borrow `&[i64]` directly from the
// caller's stack!
fn sum_in_parallel_scoped(numbers: &[i64], worker_count: usize) -> i64 {
    if numbers.is_empty() {
        return 0;
    }

    let workers = worker_count.clamp(1, numbers.len());
    let chunk_size = numbers.len().div_ceil(workers);

    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for chunk in numbers.chunks(chunk_size) {
            // `chunk` has type `&[i64]` -- zero allocations, zero cloning!
            let handle = scope.spawn(move || chunk.iter().sum::<i64>());
            handles.push(handle);
        }

        let mut total = 0_i64;
        for handle in handles {
            total += handle.join().expect("summing worker should not panic");
        }
        total
    })
}

// Scoped threads also work with mutable borrows when the borrows do not
// overlap! `chunks_mut` splits `&mut [i64]` into disjoint `&mut [i64]` pieces.
// Rust's borrow checker verifies at compile time that no two threads can ever
// mutate the same element at the same time (preventing data races before the
// program even runs).
fn scale_in_place_scoped(values: &mut [i64], factor: i64, worker_count: usize) {
    if values.is_empty() {
        return;
    }

    let workers = worker_count.clamp(1, values.len());
    let chunk_size = values.len().div_ceil(workers);

    thread::scope(|scope| {
        for chunk in values.chunks_mut(chunk_size) {
            scope.spawn(move || {
                for item in chunk {
                    *item *= factor;
                }
            });
        }
        // Even without storing handles, `thread::scope` automatically joins
        // every spawned thread before returning here.
    });
}

// When a child thread panics, the panic is isolated to that thread and
// reported to the parent as `Err(_)` from `.join()`. Using `std::thread::Builder`
// also lets you give a thread a readable name for diagnostics.
fn run_fallible_worker(should_fail: bool) -> Result<i64, String> {
    let handle = thread::Builder::new()
        .name("checked-worker".to_string())
        .spawn(move || {
            assert!(!should_fail, "simulated worker failure");
            42
        })
        .expect("OS should allow spawning a named thread");

    match handle.join() {
        Ok(value) => Ok(value),
        Err(_) => Err("child thread panicked".to_string()),
    }
}

fn main() {
    let greeting = spawn_and_join_greeting(String::from("Ada"));
    println!("Spawned greeting: {greeting}");

    let nums = [1_i64, 2, 3, 4, 5, 6, 7, 8];
    let squares = parallel_squares(&nums, 3);
    println!("Parallel squares: {squares:?}");

    let one_to_hundred: Vec<i64> = (1..=100).collect();
    let total = sum_in_parallel_scoped(&one_to_hundred, 4);
    println!("Scoped parallel sum of 1..=100: {total}");

    let mut data = [1_i64, 2, 3, 4, 5, 6];
    scale_in_place_scoped(&mut data, 3, 2);
    println!("Scoped in-place scale (*3): {data:?}");

    // Demonstrate that a panic in a child thread returns Err from join()
    // without crashing the main thread. (Here we check the happy path in main
    // and check the panic path cleanly without printing a backtrace on stdout.)
    let healthy = run_fallible_worker(false);
    assert_eq!(healthy, Ok(42));
    // Silence the default panic hook only while demonstrating a caught panic.
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = run_fallible_worker(true).is_err();
    std::panic::set_hook(prev_hook);
    println!("Child panic caught by join(): {caught}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. `std::thread::spawn` launches an OS thread and returns a `JoinHandle<T>`;
//    always collect handles before calling `.join()` so threads actually run
//    in parallel.
// 2. `thread::spawn` requires a `'static` closure, so use `move` to transfer
//    owned data into the new thread (forgetting `move` triggers `E0373`).
// 3. `std::thread::scope` guarantees all scoped threads finish before the scope
//    exits, allowing threads to borrow stack slices (`&[T]` or disjoint
//    `&mut [T]`) with zero cloning.
// 4. `.join()` returns `thread::Result<T>`, turning a panic inside a child
//    thread into an `Err` the parent can inspect instead of crashing silently.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_and_join_returns_greeting() {
        assert_eq!(
            spawn_and_join_greeting(String::from("Grace")),
            "Hello from worker thread, Grace!"
        );
    }

    #[test]
    fn parallel_squares_handles_empty_single_and_many() {
        assert_eq!(parallel_squares(&[], 4), Vec::<i64>::new());
        assert_eq!(parallel_squares(&[5], 4), vec![25]);
        assert_eq!(
            parallel_squares(&[1, 2, 3, 4, 5, 6, 7], 0),
            vec![1, 4, 9, 16, 25, 36, 49]
        );
        assert_eq!(
            parallel_squares(&[1, 2, 3, 4, 5, 6, 7], 3),
            vec![1, 4, 9, 16, 25, 36, 49]
        );
    }

    #[test]
    fn scoped_sum_matches_sequential_sum() {
        let data: Vec<i64> = (1..=500).collect();
        let expected: i64 = data.iter().sum();
        assert_eq!(sum_in_parallel_scoped(&[], 4), 0);
        assert_eq!(sum_in_parallel_scoped(&data, 1), expected);
        assert_eq!(sum_in_parallel_scoped(&data, 4), expected);
        assert_eq!(sum_in_parallel_scoped(&data, 16), expected);
    }

    #[test]
    fn scoped_in_place_scale_mutates_all_elements() {
        let mut empty: [i64; 0] = [];
        scale_in_place_scoped(&mut empty, 5, 2);
        assert_eq!(empty, []);

        let mut values = [10, 20, 30, 40, 50];
        scale_in_place_scoped(&mut values, 2, 3);
        assert_eq!(values, [20, 40, 60, 80, 100]);
    }

    #[test]
    fn fallible_worker_reports_ok_and_panic_err() {
        assert_eq!(run_fallible_worker(false), Ok(42));
        assert_eq!(
            run_fallible_worker(true),
            Err("child thread panicked".to_string())
        );
    }
}
