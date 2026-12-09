//! # Exercise 3: Fixed-Size Channel Worker Pool
//!
//! Write `cube_in_pool(inputs: &[i64], workers: usize) -> Vec<(usize, i64)>`:
//! - Return an empty vector when `inputs` is empty.
//! - Clamp `workers` to `1..=inputs.len()`.
//! - Start `workers` long-lived threads, each receiving `(index, value)` jobs
//!   from its own `mpsc` inbox and sending `(index, value * value * value)`
//!   back over a shared cloned result `Sender`.
//! - Dispatch jobs round-robin, close every job inbox to shut workers down
//!   cleanly, collect all results with `recv_timeout`, join all threads, and
//!   return the pairs sorted by `index`.

#[must_use]
pub fn cube_in_pool(inputs: &[i64], workers: usize) -> Vec<(usize, i64)> {
    let _ = (inputs, workers);
    todo!()
}
