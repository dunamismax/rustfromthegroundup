// Compile-fail example for Lesson 47: Threads.
// Expected error: E0373 (closure may outlive the current function, but it
// borrows a local variable).
//
// Why it fails: `std::thread::spawn` requires a `'static` closure because the
// new OS thread could outlive `main`'s stack frame. Without `move`, the
// closure tries to borrow `numbers` by reference.
//
// Fix: add `move` before `||` so ownership of `numbers` moves into the thread
// (or use `std::thread::scope` if you want to borrow `numbers` safely).

use std::thread;

fn main() {
    let numbers = vec![10, 20, 30];

    let handle = thread::spawn(|| {
        println!("Numbers from thread: {numbers:?}");
    });

    handle.join().expect("thread should finish");
}
