//! # Exercise 1: A `string_set!` Literal Macro
//!
//! Implement `#[macro_export] macro_rules! string_set` so `string_set![]`
//! returns an empty `std::collections::HashSet<String>` and
//! `string_set!["a", "b",]` (with an optional trailing comma) inserts each
//! item converted with `String::from(...)` and returns the populated set. Use
//! the full path `::std::collections::HashSet` inside the macro expansion so
//! callers do not need to import `HashSet`.

/// Builds a `std::collections::HashSet<String>` from zero or more string items.
#[macro_export]
macro_rules! string_set {
    () => {{
        let set: ::std::collections::HashSet<String> =
            todo!("return an empty ::std::collections::HashSet::<String>::new()");
        set
    }};
    ( $( $item:expr ),+ $(,)? ) => {{
        $( let _ = $item; )+
        let set: ::std::collections::HashSet<String> =
            todo!("insert each String::from($item) into a HashSet and return it");
        set
    }};
}
