use std::sync::atomic::{AtomicU64, Ordering};

fn main() {
    let next_id = AtomicU64::new(1);
    let ids = [
        next_id.fetch_add(1, Ordering::Relaxed),
        next_id.fetch_add(1, Ordering::Relaxed),
        next_id.fetch_add(1, Ordering::Relaxed),
    ];
    println!("ids = {ids:?}");
}
