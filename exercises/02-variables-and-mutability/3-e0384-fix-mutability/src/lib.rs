//! # Exercise 3: Fix Immutable Reassignment (`E0384`)
//!
//! This starter fails to compile with error `E0384` because `level` is
//! immutable. Run `cargo check -p x02-3-e0384-fix-mutability`, read the error
//! message, and fix `next_level` so it compiles cleanly and returns `2`.

pub fn next_level() -> i32 {
    let level = 1;
    level = 2;
    level
}
