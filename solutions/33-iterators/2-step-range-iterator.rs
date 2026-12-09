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
        Self {
            current: start,
            end,
            step,
        }
    }
}

impl Iterator for StepRange {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.step <= 0 || self.current >= self.end {
            return None;
        }
        let value = self.current;
        self.current = self.current.saturating_add(self.step);
        Some(value)
    }
}
