//! # Lesson 3: Numbers and Types
//!
//! Part 1: First Steps. First published 2026-12-06.
//!
//! Rust's core scalar types -- integers, floating-point numbers, booleans, and
//! characters -- plus type annotations, explicit `as` casts, and how Rust
//! handles integer overflow.
//!
//! Run it with: `cargo run -p l03-numbers-and-types`

// --- LESSON START ---

// Every value in Rust has a fixed TYPE known at compile time. Often the
// compiler figures out the type on its own (TYPE INFERENCE), and whenever you
// want to be explicit -- or when multiple types could fit -- you write a
// TYPE ANNOTATION such as `let count: u8 = 200;`.

// --- Part 1: Integers ---
//
// An INTEGER is a whole number with no decimal point. Rust names integer types
// by sign (`i` for signed, `u` for unsigned) and bit width:
//   Signed:   i8, i16, i32, i64, i128, isize
//   Unsigned: u8, u16, u32, u64, u128, usize
//
// `i32` is the default for whole numbers. Underscores (`1_000_000`) are
// ignored by the compiler and make big numbers easier to read.
//
// Dividing two integers drops the fractional part (truncating toward zero),
// and `%` computes the remainder.
fn whole_quotient() -> i32 {
    let cookies: i32 = 7;
    let people: i32 = 2;
    cookies / people
}

fn whole_remainder() -> i32 {
    let cookies: i32 = 7;
    let people: i32 = 2;
    cookies % people
}

// --- Part 2: Floating-Point Numbers and `as` Casts ---
//
// A FLOATING-POINT number has a decimal point: `f32` (single precision) or
// `f64` (double precision, the default).
//
// Rust NEVER silently converts an integer into a float (or vice versa). To
// divide a whole-number total by a whole-number count and keep the decimal
// part, perform an explicit CAST with `as`.
fn average_of_three_scores() -> f64 {
    let total_points: i32 = 25;
    let count: i32 = 3;
    (total_points as f64) / (count as f64)
}

// `as` casts work between any numeric primitives, including conversions that
// may drop fractional digits (`3.9_f64 as i32` becomes `3`).
fn truncate_float_to_int() -> i32 {
    let exact: f64 = 3.9;
    // Truncation is intentional here to demonstrate what `as` does to decimals.
    exact as i32
}

// --- Part 3: Booleans and Characters ---
//
// A BOOLEAN (`bool`) is either `true` or `false`. Comparisons like `>=`, `==`,
// and `<` produce a `bool`, and `&&` (and), `||` (or), and `!` (not) combine
// them.
fn is_ready_for_launch() -> bool {
    let fuel_percent: u8 = 90;
    let hatch_closed: bool = true;
    fuel_percent >= 80 && hatch_closed
}

// A CHARACTER (`char`) is written in single quotes (`'A'`), not double quotes.
// Every `char` is 4 bytes and can hold any Unicode scalar value (Lesson 7
// explores UTF-8 and Unicode in detail).
fn top_grade() -> char {
    'A'
}

// --- Part 4: Integer Overflow ---
//
// A `u8` holds values from `0` to `255` (`u8::MAX`). Adding `1` to `255_u8`
// causes integer OVERFLOW:
// - In debug builds (`cargo run`), plain `255_u8 + 1` PANICS so bugs surface
//   immediately.
// - In release builds (`cargo run --release`), plain `+` wraps silently to `0`.
//
// Whenever overflow is possible, choose the exact behavior you want with one
// of three built-in methods:
// - `checked_add`: returns whether it fit (Lesson 22 teaches `Option`; here
//   `.is_none()` gives a `bool` telling us overflow occurred).
// - `wrapping_add`: wraps around modulo 256 (`255 + 1 -> 0`).
// - `saturating_add`: clamps at the maximum value (`255 + 1 -> 255`).
fn byte_overflow_did_fail() -> bool {
    let max_byte: u8 = u8::MAX;
    max_byte.checked_add(1).is_none()
}

fn byte_overflow_wrapped() -> u8 {
    let max_byte: u8 = u8::MAX;
    max_byte.wrapping_add(1)
}

fn byte_overflow_saturated() -> u8 {
    let max_byte: u8 = u8::MAX;
    max_byte.saturating_add(1)
}

fn main() {
    let q = whole_quotient();
    let r = whole_remainder();
    println!("7 / 2 = {q}, remainder {r}");

    // `{avg:.2}` prints a floating-point number rounded to 2 decimal places.
    let avg = average_of_three_scores();
    let truncated = truncate_float_to_int();
    println!("Average of 3 scores totaling 25: {avg:.2} (3.9 as i32 = {truncated})");

    let ready = is_ready_for_launch();
    let grade = top_grade();
    println!("Ready: {ready}, grade: {grade}");

    let overflowed = byte_overflow_did_fail();
    let wrapped = byte_overflow_wrapped();
    let saturated = byte_overflow_saturated();
    println!(
        "255u8 + 1 -> checked overflowed: {overflowed}, wrapping: {wrapped}, saturating: {saturated}"
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Signed integers (`i8`..`i128`, `isize`) allow negatives; unsigned integers
//   (`u8`..`u128`, `usize`) start at 0. `i32` and `f64` are the defaults.
// - Integer division (`7 / 2`) truncates to a whole number (`3`); `%` gives
//   the remainder (`1`).
// - Rust never mixes types implicitly (assigning an `i32` to an `f64` fails
//   with `E0308`); convert explicitly with `as`.
// - `bool` holds `true`/`false`; `char` holds one character in single quotes.
// - Plain integer overflow panics in debug builds and wraps in release builds;
//   use `checked_`, `wrapping_`, or `saturating_` methods to be explicit.

// Automated tests (`cargo test -p l03-numbers-and-types`).
// `#[test]` marks each test; `assert!` checks a `bool` and `assert_eq!` checks equality.
#[cfg(test)]
mod tests {
    use super::{
        average_of_three_scores, byte_overflow_did_fail, byte_overflow_saturated,
        byte_overflow_wrapped, is_ready_for_launch, top_grade, truncate_float_to_int,
        whole_quotient, whole_remainder,
    };

    #[test]
    fn integer_division_and_remainder() {
        assert_eq!(whole_quotient(), 3);
        assert_eq!(whole_remainder(), 1);
    }

    #[test]
    fn float_average_and_truncating_cast() {
        let diff = (average_of_three_scores() - (25.0 / 3.0)).abs();
        assert!(diff < 1e-12);
        assert_eq!(truncate_float_to_int(), 3);
    }

    #[test]
    fn boolean_and_char_values() {
        assert!(is_ready_for_launch());
        assert_eq!(top_grade(), 'A');
    }

    #[test]
    fn overflow_methods_behave_explicitly() {
        assert!(byte_overflow_did_fail());
        assert_eq!(byte_overflow_wrapped(), 0);
        assert_eq!(byte_overflow_saturated(), 255);
    }
}
