//! # Exercise 2: Tuple Structs and Struct Update Syntax
//!
//! Using the `Rgb` tuple struct and `Pixel` struct below, implement two
//! functions:
//! - `move_pixel(pixel: Pixel, new_x: i32, new_y: i32) -> Pixel`: return a new
//!   `Pixel` at `(new_x, new_y)` keeping the original `color` with struct
//!   update syntax (`..pixel`).
//! - `is_grayscale(color: &Rgb) -> bool`: return `true` when all three color
//!   channels (`.0`, `.1`, `.2`) are equal.

#[derive(Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Debug)]
pub struct Pixel {
    pub x: i32,
    pub y: i32,
    pub color: Rgb,
}

pub fn move_pixel(pixel: Pixel, new_x: i32, new_y: i32) -> Pixel {
    let _ = (pixel, new_x, new_y);
    todo!()
}

pub fn is_grayscale(color: &Rgb) -> bool {
    let _ = color;
    todo!()
}
