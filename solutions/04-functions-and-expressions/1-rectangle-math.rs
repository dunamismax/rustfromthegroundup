//! # Exercise 1: Rectangle Area and Perimeter
//!
//! Implement `rectangle_area` to return `width * height` and
//! `rectangle_perimeter` to return `2 * (width + height)` as expression bodies
//! with no trailing semicolons.

pub fn rectangle_area(width: i32, height: i32) -> i32 {
    // No semicolon: this expression is the function's return value.
    width * height
}

pub fn rectangle_perimeter(width: i32, height: i32) -> i32 {
    // Parentheses ensure addition happens before multiplying by 2.
    2 * (width + height)
}
