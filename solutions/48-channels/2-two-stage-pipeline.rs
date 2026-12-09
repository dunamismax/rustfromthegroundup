//! # Exercise 2: Two-Stage Bounded Channel Pipeline
//!
//! Write `transform_pipeline(values: Vec<i64>) -> Vec<i64>` using two worker
//! threads connected by bounded `std::sync::mpsc::sync_channel(4)` channels:
//! - Stage 1 multiplies each value by `2` and sends it to Stage 2.
//! - Stage 2 keeps only values that are `>= 10` and sends them to the caller.
//! - The caller collects all outputs (using `recv_timeout`), joins both worker
//!   threads, and returns the preserved-order results.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[must_use]
pub fn transform_pipeline(values: Vec<i64>) -> Vec<i64> {
    let (stage1_tx, stage1_rx) = mpsc::sync_channel(4);
    let (stage2_tx, stage2_rx) = mpsc::sync_channel(4);

    // Stage 1 owns `values` and `stage1_tx`; dropping `stage1_tx` at the end
    // of the thread automatically signals Stage 2 that no more items arrive.
    let stage1 = thread::spawn(move || {
        for value in values {
            if stage1_tx.send(value * 2).is_err() {
                break;
            }
        }
    });

    // Stage 2 reads until `stage1_rx` disconnects, then exits and drops
    // `stage2_tx` to close the final channel.
    let stage2 = thread::spawn(move || {
        for doubled in stage1_rx {
            if doubled >= 10 && stage2_tx.send(doubled).is_err() {
                break;
            }
        }
    });

    let timeout = Duration::from_secs(5);
    let mut output = Vec::new();
    loop {
        match stage2_rx.recv_timeout(timeout) {
            Ok(v) => output.push(v),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out reading from two-stage pipeline");
            }
        }
    }

    stage1.join().expect("stage 1 thread should not panic");
    stage2.join().expect("stage 2 thread should not panic");
    output
}
