//! # Exercise 3: Fix Non-`Sync` `RefCell` Inside `Arc` (`E0277`)
//!
//! This starter does not compile because it triggers compiler error `E0277`.
//! Run `cargo check -p x50-3-e0277-fix-refcell-not-sync`, read why `RefCell`
//! cannot be shared inside an `Arc` across threads, and replace `RefCell` with
//! the thread-safe interior-mutability lock so the crate compiles cleanly.

use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

#[must_use]
pub fn append_from_worker(initial: &str, suffix: &str) -> String {
    let note = Arc::new(RefCell::new(initial.to_string()));
    let shared = Arc::clone(&note);
    let extra = suffix.to_string();

    let handle = thread::spawn(move || {
        shared.borrow_mut().push_str(&extra);
    });
    handle.join().expect("worker should finish");
    note.borrow().clone()
}
