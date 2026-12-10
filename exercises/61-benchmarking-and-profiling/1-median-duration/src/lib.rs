//! # Exercise 1: Summarize Benchmark Samples
//!
//! Implement `min_and_median(samples: &[Duration]) -> Option<(Duration, Duration)>`.
//! Return `None` for an empty slice. Otherwise sort a copy of `samples` and
//! return `Some((min, median))`, where `median` is `sorted[sorted.len() / 2]`.

use std::time::Duration;

#[must_use]
pub fn min_and_median(_samples: &[Duration]) -> Option<(Duration, Duration)> {
    todo!("return None if empty, else (min, sorted[len / 2])")
}
