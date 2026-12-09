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
    // Save an independent owned copy first, then mutate `draft` in place.
    let snapshot = draft.clone();
    draft.push_str(addition);
    snapshot
}

pub fn repeat_borrowed(piece: &str, count: usize) -> String {
    // Preallocate the exact capacity once and borrow `piece` on every iteration.
    let mut out = String::with_capacity(piece.len() * count);
    for _ in 0..count {
        out.push_str(piece);
    }
    out
}
