//! # Exercise 1: Parallel Byte Histogram with `Arc<Mutex<_>>`
//!
//! Write `count_bytes_parallel(chunks: Vec<Vec<u8>>) -> [usize; 256]`:
//! - Share a single `Arc<Mutex<[usize; 256]>>` across one spawned thread per
//!   chunk.
//! - Compute a local `[usize; 256]` count inside each thread first, then lock
//!   the shared mutex once to add the local counts in.
//! - Join every thread and return the final `[usize; 256]` histogram.

use std::sync::{Arc, Mutex};
use std::thread;

#[must_use]
pub fn count_bytes_parallel(chunks: Vec<Vec<u8>>) -> [usize; 256] {
    let totals = Arc::new(Mutex::new([0_usize; 256]));
    let mut handles = Vec::with_capacity(chunks.len());

    for chunk in chunks {
        let shared = Arc::clone(&totals);
        handles.push(thread::spawn(move || {
            // Count locally first so each thread acquires the mutex only once
            // instead of locking on every single byte.
            let mut local = [0_usize; 256];
            for byte in chunk {
                local[usize::from(byte)] += 1;
            }

            let mut guard = shared.lock().expect("histogram mutex not poisoned");
            for (slot, count) in guard.iter_mut().zip(local) {
                *slot += count;
            }
        }));
    }

    for handle in handles {
        handle.join().expect("histogram worker should not panic");
    }

    *totals.lock().expect("histogram mutex not poisoned")
}
