//! # Exercise 2: Repeat Text Without Reallocating
//!
//! Implement `repeat_without_realloc`: preallocate a `String` using
//! `String::with_capacity(piece.len() * times)`, record its initial capacity,
//! append `piece` `times` times with `.push_str(piece)`, and return
//! `(built_string, stayed_same_capacity)` where `stayed_same_capacity` is
//! `built.capacity() == initial_cap`.

pub fn repeat_without_realloc(piece: &str, times: usize) -> (String, bool) {
    let _ = piece;
    let _ = times;
    todo!()
}
