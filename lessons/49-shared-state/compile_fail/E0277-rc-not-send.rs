// Compile-fail example for Lesson 49: Shared State.
// Expected error: E0277 (`Rc<i32>` cannot be sent between threads safely).
//
// Why it fails: `Rc<T>` updates its reference count without atomic CPU
// instructions, so it does not implement `Send`. Sending an `Rc` across
// threads would race on the reference count and could cause a use-after-free.
//
// Fix: replace `std::rc::Rc` with `std::sync::Arc`.

use std::rc::Rc;
use std::thread;

fn main() {
    let shared = Rc::new(42);
    let cloned = Rc::clone(&shared);

    let handle = thread::spawn(move || {
        println!("Value from thread: {cloned}");
    });

    handle.join().expect("thread should finish");
}
