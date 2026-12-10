//! # Exercise 2: Sound Disjoint Mutable References
//!
//! Implement `get_two_mut<T>(slice: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)>`.
//! Return `None` if `i == j` (to prevent aliasing `&mut T` undefined behavior!)
//! or if either index is out of bounds. Otherwise return `Some((&mut slice[i], &mut slice[j]))`
//! derived soundly from a single base `as_mut_ptr()`.

#[must_use]
pub fn get_two_mut<T>(_slice: &mut [T], _i: usize, _j: usize) -> Option<(&mut T, &mut T)> {
    todo!("check i != j and both bounds before creating two disjoint &mut T references")
}
