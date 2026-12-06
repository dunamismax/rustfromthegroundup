//! # Exercise 1: Temperature Conversion
//!
//! Convert the whole-number Celsius temperature `celsius` (`i32`) into
//! Fahrenheit (`f64`) using the formula `celsius * 9.0 / 5.0 + 32.0`.
//! Remember that Rust requires converting `celsius` to `f64` explicitly before
//! multiplying by `9.0`.

pub fn celsius_to_fahrenheit(celsius: i32) -> f64 {
    // Cast `celsius` to `f64` with `as` before arithmetic so multiplying by
    // `9.0` and dividing by `5.0` keeps the fractional part.
    (celsius as f64) * 9.0 / 5.0 + 32.0
}
