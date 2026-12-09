use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let total = Arc::new(Mutex::new(0_i32));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let shared = Arc::clone(&total);
        handles.push(thread::spawn(move || {
            for _ in 0..10 {
                *shared.lock().expect("lock") += 1;
            }
        }));
    }
    for h in handles {
        h.join().expect("join");
    }
    println!("total = {}", *total.lock().expect("lock"));
}
