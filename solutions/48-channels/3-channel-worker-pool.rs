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

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[must_use]
pub fn cube_in_pool(inputs: &[i64], workers: usize) -> Vec<(usize, i64)> {
    if inputs.is_empty() {
        return Vec::new();
    }

    let worker_count = workers.clamp(1, inputs.len());
    let (result_tx, result_rx) = mpsc::channel();
    let mut inboxes = Vec::with_capacity(worker_count);
    let mut handles = Vec::with_capacity(worker_count);

    for _ in 0..worker_count {
        let (job_tx, job_rx) = mpsc::channel::<(usize, i64)>();
        let worker_result_tx = result_tx.clone();
        handles.push(thread::spawn(move || {
            for (index, value) in job_rx {
                if worker_result_tx
                    .send((index, value * value * value))
                    .is_err()
                {
                    break;
                }
            }
        }));
        inboxes.push(job_tx);
    }

    // Drop the dispatcher's copy so `result_rx` disconnects when all workers exit.
    drop(result_tx);

    for (index, &value) in inputs.iter().enumerate() {
        inboxes[index % worker_count]
            .send((index, value))
            .expect("worker thread stays alive until inboxes drop");
    }

    // Closing all job inboxes lets every worker exit its `for` loop cleanly.
    drop(inboxes);

    let timeout = Duration::from_secs(5);
    let mut results = Vec::with_capacity(inputs.len());
    loop {
        match result_rx.recv_timeout(timeout) {
            Ok(pair) => results.push(pair),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out waiting for worker pool results");
            }
        }
    }

    for handle in handles {
        handle.join().expect("pool worker should not panic");
    }

    results.sort_by_key(|(index, _)| *index);
    results
}
