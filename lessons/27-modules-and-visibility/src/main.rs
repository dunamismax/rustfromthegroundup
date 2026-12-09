//! Binary crate (`src/main.rs`) for Lesson 27: Modules and Visibility.
//!
//! Notice `src/main.rs` does NOT declare `mod catalog;` a second time!
//! Instead, it imports public items from this package's library crate
//! (`l27_modules_and_visibility`), keeping `main` thin and ensuring the
//! binary uses the exact same public API as any external caller.

use l27_modules_and_visibility::{Item, format_receipt};

fn main() -> Result<(), String> {
    let cart = [
        Item::new(String::from("Notebook"), 450, 2)?,
        Item::new(String::from("Pen"), 125, 3)?,
    ];

    println!("{}", format_receipt(&cart));
    Ok(())
}

// KEY TAKEAWAYS:
// - A package can contain both a library crate (`src/lib.rs`) and a binary
//   crate (`src/main.rs`); `main.rs` imports from the library by its crate
//   name rather than re-declaring `mod` files.
// - `mod name;` tells Cargo/rustc to load `src/name.rs` (or `src/name/mod.rs`).
// - Everything is private by default -- including struct fields on a `pub`
//   struct. Mark items and fields `pub` intentionally to protect invariants.
// - Calling a private function or type fails with `E0603`; accessing a private
//   struct field fails with `E0616`.
// - Use `use` for shorter paths (`crate::...`, `super::...`) and `pub use` to
//   re-export key types at the crate root.
