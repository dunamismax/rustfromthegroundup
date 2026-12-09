//! # Exercise 2: Two-Stage Bounded Channel Pipeline
//!
//! Write `transform_pipeline(values: Vec<i64>) -> Vec<i64>` using two worker
//! threads connected by bounded `std::sync::mpsc::sync_channel(4)` channels:
//! - Stage 1 multiplies each value by `2` and sends it to Stage 2.
//! - Stage 2 keeps only values that are `>= 10` and sends them to the caller.
//! - The caller collects all outputs (using `recv_timeout`), joins both worker
//!   threads, and returns the preserved-order results.

#[must_use]
pub fn transform_pipeline(values: Vec<i64>) -> Vec<i64> {
    let _ = values;
    todo!()
}
