//! # Exercise 3: Fix Non-`Sync` `RefCell` Inside `Arc` (`E0277`)
//!
//! This starter does not compile because it triggers compiler error `E0277`.
//! Run `cargo check -p x50-3-e0277-fix-refcell-not-sync`, read why `RefCell`
//! cannot be shared inside an `Arc` across threads, and replace `RefCell` with
//! the thread-safe interior-mutability lock so the crate compiles cleanly.

use std::sync::{Arc, Mutex};
use std::thread;

#[must_use]
pub fn append_from_worker(initial: &str, suffix: &str) -> String {
    // `Arc<T>` is `Send` only when `T: Send + Sync`. `RefCell<String>` is
    // `Send` but NOT `Sync`, so `Arc<RefCell<String>>` cannot cross threads.
    // Replacing `RefCell` with `Mutex` makes the interior mutability `Sync`.
    let note = Arc::new(Mutex::new(initial.to_string()));
    let shared = Arc::clone(&note);
    let extra = suffix.to_string();

    let handle = thread::spawn(move || {
        shared.lock().expect("lock").push_str(&extra);
    });
    handle.join().expect("worker should finish");
    note.lock().expect("lock").clone()
}
