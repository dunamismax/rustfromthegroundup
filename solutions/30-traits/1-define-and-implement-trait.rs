//! # Exercise 1: Defining a Trait With a Default Method
//!
//! Complete the `Measurable` trait and implement it for `Rectangle` and
//! `Square`:
//! - `Measurable::area(&self) -> f64` (required method).
//! - `Measurable::label(&self) -> String` (default method) returning
//!   `format!("area = {:.1}", self.area())`.
//! - `Rectangle` implements `area()` (`width * height`) and inherits the
//!   default `label()`.
//! - `Square` implements `area()` (`side * side`) AND overrides `label()` to
//!   return `format!("square ({:.1}x{:.1}) = {:.1}", self.side, self.side, self.area())`.

pub trait Measurable {
    fn area(&self) -> f64;

    // Default methods can call required methods on `self`.
    fn label(&self) -> String {
        format!("area = {:.1}", self.area())
    }
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub struct Square {
    pub side: f64,
}

impl Measurable for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl Measurable for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }

    // Overriding replaces the default implementation only for `Square`.
    fn label(&self) -> String {
        format!(
            "square ({:.1}x{:.1}) = {:.1}",
            self.side,
            self.side,
            self.area()
        )
    }
}
