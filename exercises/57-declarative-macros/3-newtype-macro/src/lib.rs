//! # Exercise 3: Generating Strongly Typed IDs with a Macro
//!
//! Implement `#[macro_export] macro_rules! define_id` taking
//! `($name:ident, $inner:ty)` so it expands to a `pub struct $name($inner);`
//! deriving `Debug, Clone, Copy, PartialEq, Eq`, plus an `impl $name` block
//! with `pub fn new(raw: $inner) -> Self` and `pub fn raw(self) -> $inner`.

/// Generates a strongly typed tuple-struct wrapper around `$inner`.
#[macro_export]
macro_rules! define_id {
    ($name:ident, $inner:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name($inner);

        impl $name {
            pub fn new(_raw: $inner) -> Self {
                todo!("construct Self(raw)")
            }

            pub fn raw(self) -> $inner {
                todo!("return self.0")
            }
        }
    };
}
