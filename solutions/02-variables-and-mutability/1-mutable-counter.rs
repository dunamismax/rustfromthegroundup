//! # Exercise 1: Mutable Counter
//!
//! Inside `final_count`, create a mutable variable starting at `0`, add `5`,
//! add `7`, subtract `2`, and return the final value (`10`).

pub fn final_count() -> i32 {
    // `mut` opts into updating `count` in place across the three steps.
    let mut count = 0;
    count += 5;
    count += 7;
    count -= 2;
    count
}
