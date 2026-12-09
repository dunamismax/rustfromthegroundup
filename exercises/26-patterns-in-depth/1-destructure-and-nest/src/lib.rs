//! # Exercise 1: Destructuring Structs and Nested Enums
//!
//! Using `Coords` and `Pin` below, implement `describe_pin(pin: &Pin) -> String`:
//! - `Pin::Home(Coords { x: 0, y: 0 })` returns `"home at origin"`.
//! - Any other `Pin::Home(Coords { x, y })` returns `format!("home at ({x}, {y})")`.
//! - `Pin::Work { label, at: Coords { x, y } }` returns
//!   `format!("work '{label}' at ({x}, {y})")`.

#[derive(Debug)]
pub struct Coords {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug)]
pub enum Pin {
    Home(Coords),
    Work { label: String, at: Coords },
}

pub fn describe_pin(pin: &Pin) -> String {
    let _ = pin;
    todo!()
}
