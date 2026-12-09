//! # Exercise 1: Build a `Countdown` Iterator
//!
//! Implement `Iterator` (with `type Item = u32`) for `Countdown` so it yields
//! `start, start - 1, ..., 1` and then `None`, plus a helper:
//! - `Countdown::new(start: u32) -> Self`
//! - `impl Iterator for Countdown`
//! - `drain_countdown(start: u32) -> Vec<u32>`: collect all values from
//!   `Countdown::new(start)` using a `for` loop.

pub struct Countdown {
    current: u32,
}

impl Countdown {
    pub fn new(start: u32) -> Self {
        Self { current: start }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current == 0 {
            None
        } else {
            let value = self.current;
            self.current -= 1;
            Some(value)
        }
    }
}

pub fn drain_countdown(start: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for n in Countdown::new(start) {
        out.push(n);
    }
    out
}
