//! # Exercise 2: Repeat Text Without Reallocating
//!
//! Implement `repeat_without_realloc`: preallocate a `String` using
//! `String::with_capacity(piece.len() * times)`, record its initial capacity,
//! append `piece` `times` times with `.push_str(piece)`, and return
//! `(built_string, stayed_same_capacity)` where `stayed_same_capacity` is
//! `built.capacity() == initial_cap`.

pub fn repeat_without_realloc(piece: &str, times: usize) -> (String, bool) {
    // `.len()` is in UTF-8 bytes, which matches what `with_capacity` expects.
    let mut built = String::with_capacity(piece.len() * times);
    let initial_cap = built.capacity();

    for _ in 0..times {
        built.push_str(piece);
    }

    let same_cap = built.capacity() == initial_cap;
    (built, same_cap)
}
