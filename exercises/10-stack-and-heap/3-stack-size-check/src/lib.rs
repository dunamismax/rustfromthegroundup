//! # Exercise 3: Stack Sizes of Fixed Types vs `String`
//!
//! Implement two functions using `std::mem::size_of::<T>()`:
//! - `array_of_four_i32_bytes() -> usize`: return the stack size in bytes of
//!   `[i32; 4]`.
//! - `string_header_words() -> usize`: return how many `usize`-sized words a
//!   `String` occupies on the stack (`size_of::<String>() / size_of::<usize>()`).

pub fn array_of_four_i32_bytes() -> usize {
    todo!()
}

pub fn string_header_words() -> usize {
    todo!()
}
