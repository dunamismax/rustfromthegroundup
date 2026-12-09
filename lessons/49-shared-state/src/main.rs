//! # Lesson 49: Shared State
//!
//! Part 6: Fearless Concurrency. First published 2026-12-09.
//!
//! Learn how Rust shares mutable state safely across threads using `Arc<T>`,
//! `Mutex<T>`, `RwLock<T>`, and atomics (`AtomicUsize`), why `Rc<T>` fails to
//! cross thread boundaries (`E0277`), and how consistent lock ordering
//! eliminates deadlocks.
//!
//! Run it with: `cargo run -p l49-shared-state`

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

// --- LESSON START ---

// In Lesson 36 you met `Rc<T>` for shared ownership on ONE thread. `Rc<T>`
// updates its reference count with ordinary non-atomic instructions, so
// sharing it across threads would cause a data race (and Rust rejects it with
// `E0277`).
//
// `std::sync::Arc<T>` -- ARC ("Atomically Reference Counted") -- is the
// thread-safe version of `Rc<T>`. Because `Arc<T>` only hands out `&T`, you
// pair it with a lock such as a MUTEX (`std::sync::Mutex<T>`) for shared
// mutation.
//
// Unlike C's `pthread_mutex_t`, Rust's `Mutex<T>` OWNS the value `T` inside
// it. You literally cannot access the inner data without calling `.lock()`,
// which returns a `MutexGuard<T>` that unlocks automatically via `Drop` when
// it leaves scope.
fn increment_with_mutex(threads: usize, increments_per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0_usize));
    let mut handles = Vec::with_capacity(threads);

    for _ in 0..threads {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..increments_per_thread {
                // Keep the lock guard's scope as short as possible: acquire,
                // update, and drop immediately at the end of the statement.
                let mut guard = shared.lock().expect("mutex should not be poisoned");
                *guard += 1;
            }
        }));
    }

    for handle in handles {
        handle.join().expect("counter thread should not panic");
    }

    *counter.lock().expect("mutex should not be poisoned")
}

// When many threads read shared data and writes are rare, a `Mutex<T>` forces
// readers to wait behind each other unnecessarily.
//
// A RWLOCK (`std::sync::RwLock<T>`, "Reader-Writer Lock") mirrors Rust's
// borrowing rules at runtime:
// - Any number of threads may hold `.read()` guards simultaneously.
// - A `.write()` guard requires exclusive access (no active readers or writers).
fn read_write_cache_demo() -> (Vec<String>, String) {
    let mut initial = HashMap::new();
    initial.insert("port".to_string(), "42".to_string());
    let config = Arc::new(RwLock::new(initial));

    // Phase 1: three threads read concurrently without blocking one another.
    let mut reader_handles = Vec::new();
    for _ in 0..3 {
        let shared = Arc::clone(&config);
        reader_handles.push(thread::spawn(move || {
            let guard = shared.read().expect("rwlock should not be poisoned");
            guard
                .get("port")
                .cloned()
                .expect("initial port key is present")
        }));
    }

    let mut observed = Vec::new();
    for handle in reader_handles {
        observed.push(handle.join().expect("reader thread should not panic"));
    }

    // Phase 2: once readers finish, a writer takes exclusive access to update.
    {
        let mut writer = config.write().expect("rwlock should not be poisoned");
        writer.insert("port".to_string(), "8080".to_string());
    }

    let updated = config
        .read()
        .expect("rwlock should not be poisoned")
        .get("port")
        .cloned()
        .expect("updated port key is present");

    (observed, updated)
}

// For simple counters or boolean flags, locking a `Mutex` is overkill.
// An ATOMIC type (such as `AtomicUsize` or `AtomicBool`) uses CPU atomic
// instructions so threads can update the value without any lock at all.
//
// Every atomic operation takes an `Ordering`:
// - `Ordering::Relaxed` guarantees atomicity of the counter itself (no lost
//   updates) with minimal overhead.
// - `Ordering::SeqCst` ("sequentially consistent") gives the strongest global
//   ordering guarantee and is a safe default when reading final results or
//   coordinating across multiple variables.
fn atomic_counter_demo(threads: usize, increments_per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::with_capacity(threads);

    for _ in 0..threads {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..increments_per_thread {
                shared.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }

    for handle in handles {
        handle.join().expect("atomic worker should not panic");
    }

    counter.load(Ordering::SeqCst)
}

// Rust prevents data races at compile time, but it CANNOT prevent a DEADLOCK.
//
// A classic deadlock happens when two threads lock two mutexes in opposite
// orders:
//   Thread 1: lock(A) ---> waiting for lock(B)
//   Thread 2: lock(B) ---> waiting for lock(A)
//
// Neither thread can proceed, so both hang forever.
//
// The cure is simple and ironclad: establish a TOTAL LOCK ORDER. Always lock
// the account with the smaller `id` first, regardless of whether it is the
// sender or receiver! Then no cycle can ever form.
#[derive(Debug)]
struct Account {
    id: usize,
    balance: Mutex<u64>,
}

impl Account {
    fn new(id: usize, balance: u64) -> Self {
        Self {
            id,
            balance: Mutex::new(balance),
        }
    }
}

fn transfer_ordered(from: &Account, to: &Account, amount: u64) -> bool {
    if from.id == to.id {
        return true;
    }

    // Lock in ascending `id` order every time to make circular waits impossible.
    let (first, second, from_is_first) = if from.id < to.id {
        (from, to, true)
    } else {
        (to, from, false)
    };

    let mut first_guard = first.balance.lock().expect("account lock not poisoned");
    let mut second_guard = second.balance.lock().expect("account lock not poisoned");

    let (src, dst) = if from_is_first {
        (&mut *first_guard, &mut *second_guard)
    } else {
        (&mut *second_guard, &mut *first_guard)
    };

    if *src < amount {
        return false;
    }
    *src -= amount;
    *dst += amount;
    true
}

fn deadlock_free_transfer_demo() -> (u64, u64, [u64; 2]) {
    let acc_a = Arc::new(Account::new(0, 1_000));
    let acc_b = Arc::new(Account::new(1, 1_000));
    let initial_total = 2_000_u64;

    // Thread 1 sends A -> B 100 times while Thread 2 sends B -> A 100 times.
    // Without lock ordering, these opposite-direction transfers can deadlock.
    let a1 = Arc::clone(&acc_a);
    let b1 = Arc::clone(&acc_b);
    let t1 = thread::spawn(move || {
        for _ in 0..100 {
            transfer_ordered(&a1, &b1, 5);
        }
    });

    let a2 = Arc::clone(&acc_a);
    let b2 = Arc::clone(&acc_b);
    let t2 = thread::spawn(move || {
        for _ in 0..100 {
            transfer_ordered(&b2, &a2, 5);
        }
    });

    t1.join().expect("transfer thread 1 should finish");
    t2.join().expect("transfer thread 2 should finish");

    let bal_a = *acc_a.balance.lock().expect("acc_a lock");
    let bal_b = *acc_b.balance.lock().expect("acc_b lock");
    (initial_total, bal_a + bal_b, [bal_a, bal_b])
}

fn main() {
    let mutex_total = increment_with_mutex(4, 250);
    println!("Arc<Mutex<usize>> total (4 x 250): {mutex_total}");

    let (readers, updated) = read_write_cache_demo();
    println!("RwLock readers saw initial values: {readers:?}; updated port: {updated}");

    let atomic_total = atomic_counter_demo(4, 250);
    println!("AtomicUsize total (4 x 250): {atomic_total}");

    let (before, after, balances) = deadlock_free_transfer_demo();
    println!(
        "Deadlock-free transfers conserved total: {before} == {after} (accounts: {balances:?})"
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Use `Arc<T>` (not `Rc<T>`) for shared ownership across threads; moving
//    `Rc<T>` across `thread::spawn` is rejected at compile time with `E0277`.
// 2. `Mutex<T>` owns the data it protects, enforcing locking via the type
//    system and releasing the lock automatically when its guard is dropped.
// 3. `RwLock<T>` allows multiple concurrent readers or one exclusive writer;
//    atomic types (`AtomicUsize`, `AtomicBool`) avoid locks altogether for
//    simple counters and flags.
// 4. Rust cannot prevent deadlocks at compile time: prevent them by holding
//    locks briefly and always acquiring multiple locks in a consistent order.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutex_counter_never_loses_updates() {
        assert_eq!(increment_with_mutex(8, 500), 4_000);
    }

    #[test]
    fn rwlock_allows_concurrent_readers_and_exclusive_write() {
        let (readers, updated) = read_write_cache_demo();
        assert_eq!(readers, vec!["42", "42", "42"]);
        assert_eq!(updated, "8080");
    }

    #[test]
    fn atomic_counter_matches_expected_total() {
        assert_eq!(atomic_counter_demo(8, 500), 4_000);
    }

    #[test]
    fn ordered_transfers_never_deadlock_and_conserve_money() {
        let (before, after, balances) = deadlock_free_transfer_demo();
        assert_eq!(before, after);
        assert_eq!(balances, [1_000, 1_000]);
    }

    #[test]
    fn transfer_rejects_overdraft_and_handles_self_transfer() {
        let a = Account::new(0, 50);
        let b = Account::new(1, 20);
        assert!(!transfer_ordered(&a, &b, 100));
        assert_eq!(*a.balance.lock().expect("lock"), 50);
        assert_eq!(*b.balance.lock().expect("lock"), 20);

        assert!(transfer_ordered(&a, &a, 10));
        assert_eq!(*a.balance.lock().expect("lock"), 50);
    }
}
