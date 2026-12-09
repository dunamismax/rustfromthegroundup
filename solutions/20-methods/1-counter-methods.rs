//! # Exercise 1: Implement a `Counter` With Methods
//!
//! Complete the `impl Counter` block below:
//! - `Counter::new(start: i32) -> Self`: construct a `Counter` initialized to
//!   `start`.
//! - `value(&self) -> i32`: return the current count without modifying it.
//! - `increment(&mut self)`: add `1` to the count.
//! - `add(&mut self, delta: i32)`: add `delta` (which may be negative) to the
//!   count.

#[derive(Debug)]
pub struct Counter {
    count: i32,
}

impl Counter {
    pub fn new(start: i32) -> Self {
        Self { count: start }
    }

    pub fn value(&self) -> i32 {
        self.count
    }

    pub fn increment(&mut self) {
        self.count += 1;
    }

    pub fn add(&mut self, delta: i32) {
        self.count += delta;
    }
}
