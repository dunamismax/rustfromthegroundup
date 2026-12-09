//! # Exercise 3: Fix Missing Lifetime Specifier (`E0106`)
//!
//! This starter fails to compile with error `E0106` because `shorter` takes
//! two `&str` references and returns a `&str` without telling the compiler how
//! their lifetimes relate. Run
//! `cargo check -p x16-3-e0106-fix-missing-lifetime`, read the error, and add
//! the `<'a>` lifetime parameter to `shorter`.

pub fn shorter<'a>(a: &'a str, b: &'a str) -> &'a str {
    // Linking `a`, `b`, and the return value with `'a` tells the borrow checker
    // the returned slice stays valid for the overlap of both inputs.
    if a.len() <= b.len() { a } else { b }
}
