//! # Exercise 1: Mutate Strings and Arrays in Place
//!
//! Implement two functions that modify borrowed data through `&mut`:
//! - `append_tag(text: &mut String, tag: &str)`: append `" ["`, `tag`, and
//!   `"]"` to the end of `text` in place.
//! - `double_all(values: &mut [i32; 4])`: double every element of the borrowed
//!   4-element array in place.

pub fn append_tag(text: &mut String, tag: &str) {
    // Mutating through `&mut String` edits the caller's String directly
    // without moving ownership or allocating a brand-new return String.
    text.push_str(" [");
    text.push_str(tag);
    text.push(']');
}

pub fn double_all(values: &mut [i32; 4]) {
    // Looping over `&mut [i32; 4]` yields each element as `&mut i32`, so `*value`
    // dereferences it to write the doubled number back in place.
    for value in values {
        *value *= 2;
    }
}
