//! # Exercise 2: Counting Macro Arguments Without Evaluating Them
//!
//! Implement `#[macro_export] macro_rules! count_exprs` so it returns the
//! number of comma-separated expressions passed to it (`usize`), supporting
//! zero or more arguments and an optional trailing comma, without evaluating
//! any of the argument expressions at runtime.

/// Counts how many comma-separated expressions were passed without evaluating them.
#[macro_export]
macro_rules! count_exprs {
    ( $( $expr:expr ),* $(,)? ) => {
        // `stringify!($expr)` references `$expr` so the repetition knows what
        // to repeat over, while turning `$expr` into a static `&str` literal
        // without ever evaluating it at runtime. Annotating the slice type as
        // `&[&str]` keeps the empty `count_exprs!()` case unambiguous.
        <[&str]>::len(&[ $( stringify!($expr) ),* ])
    };
}
