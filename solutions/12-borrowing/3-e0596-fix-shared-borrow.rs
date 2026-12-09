//! # Exercise 3: Fix Mutation Through Shared Reference (`E0596`)
//!
//! This starter fails to compile with error `E0596` because `view` is an
//! immutable shared reference (`&String`), so calling `view.push_str("!")` is
//! forbidden. Run `cargo check -p x12-3-e0596-fix-shared-borrow`, read the
//! error, and fix `with_exclamation` to borrow `text: &str` and return a new
//! `String` built with `format!("{text}!")`.

pub fn with_exclamation(text: &str) -> String {
    // Instead of trying to mutate through a shared reference `&owned`,
    // build and return a new owned `String` directly from the borrowed `&str`.
    format!("{text}!")
}
