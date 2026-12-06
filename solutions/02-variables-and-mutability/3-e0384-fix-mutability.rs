//! # Exercise 3: Fix Immutable Reassignment (`E0384`)
//!
//! This starter fails to compile with error `E0384` because `level` is
//! immutable. Run `cargo check -p x02-3-e0384-fix-mutability`, read the error
//! message, and fix `next_level` so it compiles cleanly and returns `2`.

pub fn next_level() -> i32 {
    // Making `level` mutable allows updating it in place (`level += 1;` reads
    // the initial `1` and stores `2`). Shadowing with `let level = 2;` would
    // also compile cleanly.
    let mut level = 1;
    level += 1;
    level
}
