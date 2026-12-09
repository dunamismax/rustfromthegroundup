//! # Exercise 3: Fix Calling an Associated Function With Dot Syntax (`E0599`)
//!
//! This starter fails to compile with error `E0599` because `Score::zero()` is
//! an associated function (it takes no `self`), so calling `current.zero()`
//! with dot syntax is rejected. Run `cargo check -p x20-3-e0599-fix-method-call`,
//! read the compiler error, and call `Score::zero()` with `::` instead.

#[derive(Debug)]
pub struct Score {
    pub points: u32,
}

impl Score {
    pub fn zero() -> Self {
        Self { points: 0 }
    }
}

pub fn reset_score(current: &Score) -> Score {
    let _ = current.points;
    // Associated functions without `self` are called on the type name with `::`.
    Score::zero()
}
