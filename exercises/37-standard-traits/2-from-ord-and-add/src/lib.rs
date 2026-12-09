//! # Exercise 2: `From`, `Ord`, and `Add` on `DurationSec`
//!
//! Complete the standard trait implementations and helper functions for
//! `DurationSec`:
//! - `impl From<u64> for DurationSec`
//! - `impl Add for DurationSec` (`type Output = Self`)
//! - `total_duration(items: &[DurationSec]) -> DurationSec`: sum all durations
//!   using `+` (starting from `DurationSec::default()`).
//! - `sorted_durations(mut items: Vec<DurationSec>) -> Vec<DurationSec>`: sort
//!   in ascending order and return the sorted `Vec`.

use std::ops::Add;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DurationSec(pub u64);

impl From<u64> for DurationSec {
    fn from(seconds: u64) -> Self {
        let _ = seconds;
        todo!()
    }
}

impl Add for DurationSec {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let _ = rhs;
        todo!()
    }
}

pub fn total_duration(items: &[DurationSec]) -> DurationSec {
    let _ = items;
    todo!()
}

pub fn sorted_durations(mut items: Vec<DurationSec>) -> Vec<DurationSec> {
    let _ = &mut items;
    todo!()
}
