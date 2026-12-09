//! # Exercise 2: A `StepRange` Iterator
//!
//! Implement `StepRange::new(start: i32, end: i32, step: i32)` and
//! `impl Iterator for StepRange` (`type Item = i32`):
//! - Yield `start`, `start + step`, `start + 2 * step`, ... while the current
//!   value is strictly less than `end`.
//! - If `step <= 0` or `start >= end`, return `None` immediately.

pub struct StepRange {
    current: i32,
    end: i32,
    step: i32,
}

impl StepRange {
    pub fn new(start: i32, end: i32, step: i32) -> Self {
        let _ = (start, end, step);
        todo!()
    }
}

impl Iterator for StepRange {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        let _ = (self.current, self.end, self.step);
        todo!()
    }
}
