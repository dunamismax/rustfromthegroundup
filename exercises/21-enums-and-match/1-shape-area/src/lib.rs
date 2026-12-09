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
        let _ = self;
        todo!()
    }

    pub fn kind(&self) -> &str {
        let _ = self;
        todo!()
    }
}
