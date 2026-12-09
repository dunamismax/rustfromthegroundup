//! # Exercise 3: Fix Two Overlapping Mutable Borrows (`E0499`)
//!
//! This starter fails to compile with error `E0499` because `first` and
//! `second` both borrow `banner` mutably at the same time. Run
//! `cargo check -p x13-3-e0499-fix-double-mut`, read the error, and reorder
//! the lines so `first`'s borrow finishes before `second` is created.

pub fn build_banner(word: &str) -> String {
    let mut banner = String::from(word);
    let first = &mut banner;
    first.push_str(" -> ");
    // `first` is never used again, so its mutable borrow ends right here.
    let second = &mut banner;
    second.push_str("ready");
    banner
}
