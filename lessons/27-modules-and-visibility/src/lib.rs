//! # Lesson 27: Modules and Visibility (`src/lib.rs`)
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Organizing a Rust package into multiple files with `mod`, `pub`, `use`,
//! a library crate plus a binary crate, and why accessing private items or
//! fields fails with `E0603` and `E0616`.
//!
//! Run it with: `cargo run -p l27-modules-and-visibility`

// --- LESSON START ---

// --- Part 1: Library Crate Root and `mod` File Discovery ---
//
// This lesson is our first multi-file package. Cargo automatically discovers
// two crates in `lessons/27-modules-and-visibility/src/`:
//
//   src/lib.rs         -> root of the library crate (`l27_modules_and_visibility`)
//   src/main.rs        -> root of the binary crate (`l27-modules-and-visibility`)
//
// A MODULE groups related types and functions into a namespace and controls
// VISIBILITY (what code outside the module is allowed to see).
//
// Writing `pub mod catalog;` in `src/lib.rs` tells the compiler to load the
// file `src/catalog.rs` (or `src/catalog/mod.rs`) as a public child module.
// Writing `pub mod formatting;` loads `src/formatting.rs` the same way.
pub mod catalog;
pub mod formatting;

// --- Part 2: Re-exporting With `pub use` ---
//
// `use` creates a shorter MODULE PATH in the current scope.
// `pub use` is a RE-EXPORT: it exposes an item from a deeper module right at
// the library crate root, so callers (including `src/main.rs`) can write
// `use l27_modules_and_visibility::{Item, format_receipt};` instead of spelling
// out the internal module layout every time.
pub use catalog::Item;
pub use formatting::format_receipt;

// --- LESSON END ---

// Automated tests (`cargo test -p l27-modules-and-visibility`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
// Notice `tests` is a child module of `lib.rs`, so `super::*` can see everything
// declared here.
#[cfg(test)]
mod tests {
    use super::{Item, format_receipt};

    #[test]
    fn re_exported_items_build_and_format_receipt() {
        let items = [
            Item::new(String::from("Book"), 1250, 1).expect("valid book item"),
            Item::new(String::from("Bookmark"), 150, 2).expect("valid bookmark item"),
        ];
        let receipt = format_receipt(&items);
        assert!(receipt.contains("- Book x1 @ $12.50 = $12.50"));
        assert!(receipt.contains("- Bookmark x2 @ $1.50 = $3.00"));
        assert!(receipt.contains("Total: $15.50"));
    }

    #[test]
    fn item_constructor_enforces_invariants_via_private_fields() {
        assert!(Item::new(String::from(""), 100, 1).is_err());
        assert!(Item::new(String::from("Tape"), 100, 0).is_err());
    }
}
