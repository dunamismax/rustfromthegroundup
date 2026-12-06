//! # Exercise 2: Shadowing and Constants
//!
//! Define a constant `BONUS: i32 = 100;`. Inside `total_points`, start with
//! `let total = 25;`, shadow `total` by adding `BONUS`, and return `total * 2`
//! (`250`) without using `mut`.

const BONUS: i32 = 100;

pub fn total_points() -> i32 {
    // Shadowing `total` creates a fresh immutable binding without needing `mut`,
    // and returning `total * 2` directly avoids a redundant final binding.
    let total = 25;
    let total = total + BONUS;
    total * 2
}
