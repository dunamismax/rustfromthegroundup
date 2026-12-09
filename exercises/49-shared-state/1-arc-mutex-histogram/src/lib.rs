//! # Exercise 1: Parallel Byte Histogram with `Arc<Mutex<_>>`
//!
//! Write `count_bytes_parallel(chunks: Vec<Vec<u8>>) -> [usize; 256]`:
//! - Share a single `Arc<Mutex<[usize; 256]>>` across one spawned thread per
//!   chunk.
//! - Compute a local `[usize; 256]` count inside each thread first, then lock
//!   the shared mutex once to add the local counts in.
//! - Join every thread and return the final `[usize; 256]` histogram.

#[must_use]
pub fn count_bytes_parallel(chunks: Vec<Vec<u8>>) -> [usize; 256] {
    let _ = chunks;
    todo!()
}
