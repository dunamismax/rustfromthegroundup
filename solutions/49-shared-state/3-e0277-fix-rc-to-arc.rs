//! # Exercise 3: Fix Non-Thread-Safe `Rc` (`E0277`)
//!
//! This starter does not compile because it triggers compiler error `E0277`.
//! Run `cargo check -p x49-3-e0277-fix-rc-to-arc`, read the compiler's
//! diagnostic, and switch from `Rc` to the thread-safe reference-counted
//! smart pointer so the crate compiles cleanly.

use std::sync::{Arc, Mutex};
use std::thread;

#[must_use]
pub fn bump_shared_counter() -> usize {
    // `Arc<T>` uses atomic reference counting and implements `Send` when
    // `T: Send + Sync`, unlike `Rc<T>`.
    let counter = Arc::new(Mutex::new(0_usize));
    let shared = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        *shared.lock().expect("lock") += 1;
    });
    handle.join().expect("thread should finish");
    *counter.lock().expect("lock")
}
