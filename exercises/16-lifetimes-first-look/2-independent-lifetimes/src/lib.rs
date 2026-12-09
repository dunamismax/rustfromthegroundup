//! # Exercise 2: Independent Lifetimes and Slice Lifetimes
//!
//! Implement two functions:
//! - `keep_left<'a>(left: &'a str, _other: &str) -> &'a str`: return `left`
//!   so the returned reference is tied ONLY to `left` and can outlive `_other`.
//! - `longer_slice<'a>(a: &'a [i32], b: &'a [i32]) -> &'a [i32]`: return
//!   whichever integer slice has more elements (`a` on a tie).

pub fn keep_left<'a>(left: &'a str, _other: &str) -> &'a str {
    let _ = left;
    todo!()
}

pub fn longer_slice<'a>(a: &'a [i32], b: &'a [i32]) -> &'a [i32] {
    let _ = a;
    let _ = b;
    todo!()
}
