//! # Exercise 3: Fix Adding a Custom Struct (`E0369`)
//!
//! This starter fails to compile with error `E0369` because `Point` does not
//! implement `std::ops::Add`, so `a + b` is rejected. Run
//! `cargo check -p x37-3-e0369-fix-add-operator`, read the compiler error, and
//! implement `std::ops::Add for Point` so `shift_point` compiles cleanly.

use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

pub fn shift_point(origin: Point, delta: Point) -> Point {
    origin + delta
}
