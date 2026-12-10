//! # Lesson 57: Declarative Macros
//!
//! Part 7: Under the Hood. First published 2026-12-09.
//!
//! Writes pattern-matching `macro_rules!` declarative macros using fragment
//! specifiers and repetitions, demonstrates Rust's macro hygiene, and explains
//! when a plain generic function is better than a macro.
//!
//! Run it with: `cargo run -p l57-declarative-macros`

use std::collections::HashMap;
use std::fmt;

// --- LESSON START ---

// You have been calling macros since Lesson 1 (`println!`, `vec!`, `format!`,
// `assert_eq!`). In Rust, a DECLARATIVE MACRO is defined with `macro_rules!`
// and works like a compile-time `match` over syntax rather than values.
//
// Unlike C's preprocessor `#define` (which blindly pastes raw text), Rust
// macros match structured syntax nodes and TOKEN TREEs (balanced tokens or
// delimited groups like `(...)`, `[...]`, `{...}`). Each metavariable names a
// FRAGMENT SPECIFIER:
//   - `$e:expr`    any Rust expression (`2 + 3`, `name.len()`)
//   - `$id:ident`  an identifier (`Meters`, `count`)
//   - `$t:ty`      a type (`i64`, `String`)
//   - `$lit:literal` a literal (`42`, `"m"`)
//   - `$tt:tt`     a single token tree
//
// Macros also support REPETITION:
//   - `$( ... ),*`  zero or more comma-separated items
//   - `$( ... ),+`  one or more comma-separated items
//   - `$(,)?`       an optional trailing comma

/// Builds a `HashMap<String, String>` from `"key" => "value"` pairs.
///
/// Notice the two arms: an empty arm `() => { ... }` and a repeated arm
/// `($( $k:expr => $v:expr ),+ $(,)?)` that accepts an optional trailing comma.
macro_rules! string_map {
    () => {
        HashMap::<String, String>::new()
    };
    ( $( $key:expr => $val:expr ),+ $(,)? ) => {{
        let mut map = HashMap::<String, String>::new();
        $(
            map.insert(String::from($key), String::from($val));
        )+
        map
    }};
}

/// Sums any number of integer expressions (variadic arity).
///
/// Ordinary Rust functions have a fixed number of parameters, so variadic
/// call syntax is one place where a declarative macro genuinely shines.
macro_rules! sum_all {
    () => {
        0_i64
    };
    ( $( $num:expr ),+ $(,)? ) => {{
        let mut total: i64 = 0;
        $(
            total += i64::from($num);
        )+
        total
    }};
}

/// Generates a strongly typed wrapper struct (`Meters`, `Seconds`, ...) along
/// with `new`, `value`, and `Display`.
///
/// Item and trait-impl generation for distinct named types is another task
/// plain functions cannot perform.
macro_rules! define_unit {
    ($name:ident, $inner:ty, $suffix:literal) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        struct $name($inner);

        impl $name {
            fn new(value: $inner) -> Self {
                Self(value)
            }

            fn value(self) -> $inner {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{} {}", self.0, $suffix)
            }
        }
    };
}

define_unit!(Meters, i64, "m");
define_unit!(Seconds, i64, "s");

/// Demonstrates MACRO HYGIENE and single evaluation of `$expr`.
///
/// This macro introduces its own local variable named `temp`. Because Rust
/// macros are hygienic for local variables, `temp` inside the macro CANNOT
/// collide with or overwrite a variable named `temp` in the caller's scope!
/// Binding `$expr` once to `temp` also avoids evaluating `$expr` twice.
macro_rules! double_once {
    ($expr:expr) => {{
        let temp = $expr;
        temp + temp
    }};
}

/// When a plain function is better: clamping any ordered value does NOT need
/// custom syntax, variadic arguments, or code generation. A generic function
/// gives clear signatures, single argument evaluation, great IDE support, and
/// crisp type errors -- prefer functions over macros whenever a function fits!
fn clamp_value<T: Ord>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

fn demo_hygiene() -> (i32, i32) {
    // Even though `double_once!` defines its own `let temp = ...`, our `temp`
    // here stays untouched at 100!
    let temp = 100;
    let doubled = double_once!(3 + 4);
    (temp, doubled)
}

fn main() {
    let config = string_map! {
        "host" => "localhost",
        "port" => "8080",
    };
    println!(
        "string_map! entries: host={}, port={}",
        config["host"], config["port"]
    );

    let sum = sum_all!(2, 4, 6, 8);
    println!("sum_all!(2, 4, 6, 8) = {sum}");

    let distance = Meters::new(120);
    let elapsed = Seconds::new(15);
    let speed = distance.value() / elapsed.value();
    println!("Generated newtypes: {distance}, {elapsed} (avg {speed} m/s)");

    let (caller_temp, doubled) = demo_hygiene();
    println!("Hygiene preserved: caller temp = {caller_temp}, macro doubled = {doubled}");

    let clamped = clamp_value(15, 0, 10);
    println!("Function vs macro: clamp_value(15, 0, 10) = {clamped}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. `macro_rules!` defines declarative macros that match structured syntax
//    fragments (`expr`, `ident`, `ty`, `literal`, `tt`) rather than raw text.
// 2. Repetitions (`$(...),*`, `$(...),+`, and optional trailing comma `$(,)?`)
//    handle variable numbers of arguments cleanly.
// 3. Local variables created inside a macro expansion are hygienic: they never
//    shadow or overwrite identically named variables in the caller's scope.
// 4. Bind `$e:expr` to a local variable if you use it more than once so side
//    effects run only once.
// 5. Reach for a plain function or generic first; use `macro_rules!` only when
//    you need variadic arguments, custom syntax, or item/impl generation.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_map_builds_empty_and_populated_maps() {
        let empty = string_map!();
        assert!(empty.is_empty());

        let populated = string_map! {
            "a" => "1",
            "b" => "2",
        };
        assert_eq!(populated.len(), 2);
        assert_eq!(populated.get("a").map(String::as_str), Some("1"));
        assert_eq!(populated.get("b").map(String::as_str), Some("2"));
    }

    #[test]
    fn sum_all_handles_empty_single_and_multiple_items() {
        assert_eq!(sum_all!(), 0);
        assert_eq!(sum_all!(7), 7);
        assert_eq!(sum_all!(2, 4, 6, 8,), 20);
    }

    #[test]
    fn define_unit_generates_distinct_displayable_types() {
        let m = Meters::new(42);
        let s = Seconds::new(9);
        assert_eq!(m.value(), 42);
        assert_eq!(s.value(), 9);
        assert_eq!(m.to_string(), "42 m");
        assert_eq!(s.to_string(), "9 s");
    }

    #[test]
    fn double_once_is_hygienic_and_evaluates_argument_once() {
        assert_eq!(demo_hygiene(), (100, 14));

        let mut calls = 0;
        let result = double_once!({
            calls += 1;
            5
        });
        assert_eq!(result, 10);
        assert_eq!(calls, 1, "expression should be evaluated only once");
    }

    #[test]
    fn generic_clamp_works_without_a_macro() {
        assert_eq!(clamp_value(-5, 0, 10), 0);
        assert_eq!(clamp_value(7, 0, 10), 7);
        assert_eq!(clamp_value(15, 0, 10), 10);
        assert_eq!(clamp_value("zebra", "ant", "dog"), "dog");
    }
}
