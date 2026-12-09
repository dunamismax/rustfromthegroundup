//! # Exercise 2: Fix Calling a Private Function in a Module (`E0603`)
//!
//! This starter fails to compile with error `E0603` because `double` inside
//! `mod math` is private by default. Run
//! `cargo check -p x27-2-e0603-fix-private-item`, read the compiler error, and
//! mark `pub fn double` so `compute_double` can call it.

mod math {
    // Making `double` public lets parent and sibling modules call it.
    pub fn double(x: i32) -> i32 {
        x * 2
    }
}

pub fn compute_double(x: i32) -> i32 {
    math::double(x)
}
