//! # Exercise 2: Snapshot Before Mutating (and Borrow When You Don't Need a Clone)
//!
//! Implement two functions:
//! - `snapshot_and_append(draft: &mut String, addition: &str) -> String`:
//!   clone `draft` to save an independent snapshot BEFORE appending `addition`
//!   to `draft` in place, and return the snapshot.
//! - `repeat_borrowed(piece: &str, count: usize) -> String`: build and return
//!   a `String` containing `piece` repeated `count` times by borrowing `piece`
//!   with `push_str` (no `.clone()` needed).

pub fn snapshot_and_append(draft: &mut String, addition: &str) -> String {
    let _ = draft;
    let _ = addition;
    todo!()
}

pub fn repeat_borrowed(piece: &str, count: usize) -> String {
    let _ = piece;
    let _ = count;
    todo!()
}
