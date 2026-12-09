//! # Exercise 3: Fix the Borrowed Thread Closure (`E0373`)
//!
//! This starter does not compile because it triggers compiler error `E0373`.
//! Run `cargo check -p x47-3-e0373-fix-spawn-move`, read the compiler's
//! diagnostic, and fix `format_in_thread` so the crate compiles cleanly.

use std::thread;

#[must_use]
pub fn format_in_thread(prefix: String, id: u32) -> String {
    let handle = thread::spawn(|| format!("{prefix}-#{id}"));
    handle.join().expect("formatting thread cannot panic")
}
