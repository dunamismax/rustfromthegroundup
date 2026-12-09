use std::sync::atomic::{AtomicUsize, Ordering};

fn main() {
    let count = AtomicUsize::new(5);
    let prev = count.fetch_add(1, Ordering::Relaxed);
    let now = count.load(Ordering::SeqCst);
    println!("prev = {prev}, now = {now}");
}
