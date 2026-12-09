//! # Exercise 2: Mutating Closures With `FnMut`
//!
//! Implement two functions that accept `FnMut` closures:
//! - `repeat_indexed<F: FnMut(usize)>(times: usize, mut action: F)`: invoke
//!   `action(i)` for each `i` from `0` up to `times` (exclusive).
//! - `count_matching<F: FnMut(i32) -> bool>(values: &[i32], mut predicate: F) -> usize`:
//!   return how many elements of `values` cause `predicate(v)` to return `true`.

pub fn repeat_indexed<F: FnMut(usize)>(times: usize, mut action: F) {
    let _ = (times, &mut action);
    todo!()
}

pub fn count_matching<F: FnMut(i32) -> bool>(values: &[i32], mut predicate: F) -> usize {
    let _ = (values, &mut predicate);
    todo!()
}
