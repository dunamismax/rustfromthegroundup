# Lesson 3: Numbers and Types

> **What you'll learn:** integer and floating-point types, `bool` and `char`, type annotations and inference, explicit `as` casts, and how Rust handles integer overflow with `checked_`, `wrapping_`, and `saturating_` methods.
>
> **Before you start:** [Lesson 1: Hello, World!](01-hello-world.md) and [Lesson 2: Variables and Mutability](02-variables-and-mutability.md).

Every value in Rust has a fixed **type** checked at compile time. Often the
compiler works out the type on its own (**type inference**), and whenever you
want to be explicit (or when several numeric sizes could fit), you write a
**type annotation** such as `let fuel_percent: u8 = 90;`.

## Integers

An **integer** is a whole number with no decimal point. Rust names every
integer type by sign and bit width:

| Size | Signed (negative to positive) | Unsigned (zero and up) |
| --- | --- | --- |
| 8-bit | `i8` (`-128`..`127`) | `u8` (`0`..`255`) |
| 16-bit | `i16` | `u16` |
| 32-bit | `i32` *(default)* | `u32` |
| 64-bit | `i64` | `u64` |
| 128-bit | `i128` | `u128` |
| pointer size | `isize` | `usize` |

Dividing two integers drops any fractional part (truncating toward zero), and
`%` gives the remainder:

```rust,noplayground
let cookies: i32 = 7;
let people: i32 = 2;
cookies / people // 3
cookies % people // 1
```

## Floating-Point Numbers and `as` Casts

A **floating-point** number stores a fractional value: `f32` (32-bit) or `f64`
(64-bit, the default).

Rust refuses to mix integers and floats silently. To compute an exact decimal
average from two `i32` values, **cast** them explicitly with `as`:

```rust,noplayground
let total_points: i32 = 25;
let count: i32 = 3;
(total_points as f64) / (count as f64)
```

Casting a float to an integer (`3.9_f64 as i32`) drops the decimal part and
produces `3`.

## Booleans and Characters

- A **boolean** (`bool`) is `true` or `false`. Comparisons (`>=`, `==`, `<`)
  produce a `bool`, and `&&` (and), `||` (or), and `!` (not) combine them.
- A **character** (`char`) is written inside single quotes (`'A'`). A Rust
  `char` is 4 bytes and represents any Unicode scalar value (Lesson 7 explores
  Unicode and UTF-8 strings).

## Integer Overflow

A `u8` cannot hold a value larger than `255` (`u8::MAX`). Adding `1` to `255`
causes integer **overflow**:

- In debug builds (`cargo run`), plain `255_u8 + 1` **panics** so bugs do not
  hide silently.
- In release builds (`cargo run --release`), plain `+` wraps around to `0`.

Whenever overflow is a real possibility, make your intent explicit:

- `checked_add(1)`: reports whether the result fit (`.is_none()` is `true` on
  overflow; Lesson 22 covers `Option` in full).
- `wrapping_add(1)`: always wraps modulo 256 (`255 + 1 -> 0`).
- `saturating_add(1)`: always clamps at the boundary (`255 + 1 -> 255`).

## When the compiler says no

Assigning an `i32` to a variable whose type is `f64` does not convert
implicitly:

```rust,noplayground
{{#include ../../lessons/03-numbers-and-types/compile_fail/E0308-mismatched-types.rs}}
```

The compiler rejects this with error code
[`E0308`](https://doc.rust-lang.org/error_codes/E0308.html):

```text
{{#include ../../lessons/03-numbers-and-types/compile_fail/E0308-mismatched-types.txt}}
```

Because `count` is an `i32` and `exact` expects `f64`, the fix is an explicit
conversion: `let exact: f64 = count as f64;`.

## Full Source

```rust,noplayground
{{#include ../../lessons/03-numbers-and-types/src/main.rs}}
```

## Run It

```sh
cargo run -p l03-numbers-and-types
```

You should see:

```text
7 / 2 = 3, remainder 1
Average of 3 scores totaling 25: 8.33 (3.9 as i32 = 3)
Ready: true, grade: A
255u8 + 1 -> checked overflowed: true, wrapping: 0, saturating: 255
```

Run the lesson's tests:

```sh
cargo test -p l03-numbers-and-types
```

## Check Yourself

<!-- course:quiz 03-numbers-and-types -->

## Try It Yourself

### Exercise 1: Temperature Conversion

Convert the whole-number Celsius temperature `celsius` (`i32`) into
Fahrenheit (`f64`) using the formula `celsius * 9.0 / 5.0 + 32.0`.
Remember that Rust requires converting `celsius` to `f64` explicitly before
multiplying by `9.0`.

<!-- course:exercise 03-numbers-and-types/1-temperature-cast -->

### Exercise 2: Explicit Byte Overflow

Implement `clamped_add` so adding two `u8` values stops at `255` instead of
overflowing, and `wrapped_add` so adding two `u8` values wraps around
modulo 256.

<!-- course:exercise 03-numbers-and-types/2-safe-byte-add -->

### Exercise 3: Fix Mismatched Types (`E0308`)

This starter fails to compile with error `E0308` because `as_float` returns
an `i32` where an `f64` is expected. Run `cargo check -p x03-3-e0308-fix-type`,
read the error message, and fix the conversion so the crate compiles cleanly.

<!-- course:exercise 03-numbers-and-types/3-e0308-fix-type -->
