//! # Exercise 3: Fix the Borrowed Thread Closure (`E0373`)
//!
//! This starter does not compile because it triggers compiler error `E0373`.
//! Run `cargo check -p x47-3-e0373-fix-spawn-move`, read the compiler's
//! diagnostic, and fix `format_in_thread` so the crate compiles cleanly.

use std::thread;

#[must_use]
pub fn format_in_thread(prefix: String, id: u32) -> String {
    // `thread::spawn` requires a `'static` closure because the spawned thread
    // could outlive this stack frame. Adding `move` transfers ownership of
    // `prefix` (and copies `id`) into the thread closure.
    let handle = thread::spawn(move || format!("{prefix}-#{id}"));
    handle.join().expect("formatting thread cannot panic")
}
