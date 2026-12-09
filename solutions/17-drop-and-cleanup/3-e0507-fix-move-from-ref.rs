//! # Exercise 3: Fix Moving Out of a Shared Reference (`E0507`)
//!
//! This starter fails to compile with error `E0507` because `pair` is a shared
//! reference (`&(String, i32)`), so returning `pair.0` attempts to move a
//! non-`Copy` `String` out from behind a reference. Run
//! `cargo check -p x17-3-e0507-fix-move-from-ref`, read the error, and return
//! `pair.0.clone()` so the caller keeps ownership of its own `String`.

pub fn extract_name(pair: &(String, i32)) -> String {
    // Cloning allocates a separate owned String, leaving the caller's tuple intact.
    pair.0.clone()
}
