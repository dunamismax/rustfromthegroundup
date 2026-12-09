//! # Exercise 1: Mutate Strings and Arrays in Place
//!
//! Implement two functions that modify borrowed data through `&mut`:
//! - `append_tag(text: &mut String, tag: &str)`: append `" ["`, `tag`, and
//!   `"]"` to the end of `text` in place.
//! - `double_all(values: &mut [i32; 4])`: double every element of the borrowed
//!   4-element array in place.

pub fn append_tag(text: &mut String, tag: &str) {
    let _ = text;
    let _ = tag;
    todo!()
}

pub fn double_all(values: &mut [i32; 4]) {
    let _ = values;
    todo!()
}
