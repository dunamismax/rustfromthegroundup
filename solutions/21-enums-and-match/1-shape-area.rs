//! # Exercise 1: Areas of Shapes With an Enum
//!
//! Using the `Shape` enum below, implement two methods inside `impl Shape`:
//! - `area(&self) -> f64`: return `std::f64::consts::PI * r * r` for
//!   `Circle(r)`, `width * height` for `Rectangle`, and `side * side` for
//!   `Square(side)`.
//! - `kind(&self) -> &str`: return `"circle"`, `"rectangle"`, or `"square"`.

#[derive(Debug)]
pub enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Square(f64),
}

impl Shape {
    pub fn area(&self) -> f64 {
        // Matching on `&self` borrows each variant's fields automatically.
        match self {
            Self::Circle(radius) => std::f64::consts::PI * radius * radius,
            Self::Rectangle { width, height } => width * height,
            Self::Square(side) => side * side,
        }
    }

    pub fn kind(&self) -> &str {
        match self {
            Self::Circle(_) => "circle",
            Self::Rectangle { .. } => "rectangle",
            Self::Square(_) => "square",
        }
    }
}
