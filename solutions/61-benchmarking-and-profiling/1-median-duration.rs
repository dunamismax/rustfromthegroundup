//! # Exercise 1: Summarize Benchmark Samples
//!
//! Implement `min_and_median(samples: &[Duration]) -> Option<(Duration, Duration)>`.
//! Return `None` for an empty slice. Otherwise sort a copy of `samples` and
//! return `Some((min, median))`, where `median` is `sorted[sorted.len() / 2]`.

use std::time::Duration;

#[must_use]
pub fn min_and_median(samples: &[Duration]) -> Option<(Duration, Duration)> {
    if samples.is_empty() {
        return None;
    }
    // Sort a local copy so the caller's slice order stays untouched.
    let mut sorted = samples.to_vec();
    sorted.sort();
    Some((sorted[0], sorted[sorted.len() / 2]))
}
