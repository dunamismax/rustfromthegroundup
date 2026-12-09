# Lesson 37: Standard Traits

> **What you'll learn:** implementing `Display`, `Default`, and `From`/`Into` for custom types, deriving `PartialEq`/`Eq`/`PartialOrd`/`Ord`/`Hash` for equality, sorting, and `HashMap` keys, operator overloading with `std::ops::Add`, and why adding custom types without `Add` fails with `E0369`.
>
> **Before you start:** [Lesson 25: Hash Maps](25-hash-maps.md), [Lesson 30: Traits](30-traits.md), and [Lesson 33: Iterators](33-iterators.md).

You can always add plain concrete methods like `format_dollars` or `add_vec` to
your structs, but implementing Rust's **standard library traits** integrates
your types with the entire language -- `{}` formatting, `..Default::default()`,
`.into()`, `==`, `.sort()`, `HashMap` keys, and the `+` operator.

## Formatting, Defaults, and Conversions

- **`std::fmt::Display`:** User-facing `{}` formatting, written by hand via
  `write!(f, ...)`. Through a **blanket implementation** in the standard
  library, implementing `Display` also grants `.to_string()` automatically.
- **`Default`:** Provides a sensible zero or starting value via
  `Type::default()`. Can be derived with `#[derive(Default)]` when every field
  implements `Default`, or written by hand for custom defaults, and pairs with
  struct update syntax (`..Default::default()`).
- **`From<A> for B` and `Into<B> for A`:** For infallible conversions, always
  implement `From`. The standard library's blanket implementation automatically
  provides `Into` in the opposite direction, so functions taking
  `impl Into<Money>` accept both `Money` and `i64`.

## Equality, Ordering, Hashing, and Operator Overloading

| Trait(s) | Usually derived? | Unlocks |
| --- | --- | --- |
| `PartialEq`, `Eq` | Yes | `==` and `!=` (`Eq` guarantees reflexivity; `f64` is only `PartialEq` because `NaN != NaN`) |
| `PartialOrd`, `Ord` | Yes | `<`, `<=`, `>`, `>=`, and `Vec::sort()` |
| `Hash` | Yes (with `Eq`) | Using the type as a `HashMap` key |
| `std::ops::Add` | No (manual) | **Operator overloading** for `a + b` (`type Output = ...;`) |

## When the compiler says no

Using `+` on a custom type that does not implement `std::ops::Add` fails at
compile time:

```rust,noplayground
{{#include ../../lessons/37-standard-traits/compile_fail/E0369-cannot-add-custom-type.rs}}
```

The compiler rejects this with error code
[`E0369`](https://doc.rust-lang.org/error_codes/E0369.html):

```text
{{#include ../../lessons/37-standard-traits/compile_fail/E0369-cannot-add-custom-type.txt}}
```

Implement `std::ops::Add for Step` (setting `type Output = Self;` and returning
`Self(self.0 + rhs.0)`) to enable `a + b`.

## Full Source

```rust,noplayground
{{#include ../../lessons/37-standard-traits/src/main.rs}}
```

## Run It

```sh
cargo run -p l37-standard-traits
```

You should see:

```text
Concrete format: $12.50, concrete add: Vec2 { x: 4, y: 6 }
Display: $12.50 and -$0.75
Default money: $0.00
From/Into: $3.25 + $1.75 = $5.00
Sorted prices: ["$0.99", "$3.25", "$12.50"]
HashMap lookup for $3.25: Some(2)
Operator + on Vec2: (1, 2) + (3, 4) = (4, 6)
```

Run the lesson's tests with:

```sh
cargo test -p l37-standard-traits
```

## Check Yourself

<!-- course:quiz 37-standard-traits -->

## Try It Yourself

### Exercise 1: Implementing `Default` and `Display`

Implement `Default` and `std::fmt::Display` for `ServerConfig`:
- `Default::default()` returns `ServerConfig { host: String::from("127.0.0.1"), port: 8080 }`.
- `Display::fmt` formats as `"host:port"` (for example `"127.0.0.1:8080"`).

<!-- course:exercise 37-standard-traits/1-display-and-default -->

### Exercise 2: `From`, `Ord`, and `Add` on `DurationSec`

Complete the standard trait implementations and helper functions for
`DurationSec`:
- `impl From<u64> for DurationSec`
- `impl Add for DurationSec` (`type Output = Self`)
- `total_duration(items: &[DurationSec]) -> DurationSec`: sum all durations
  using `+` (starting from `DurationSec::default()`).
- `sorted_durations(mut items: Vec<DurationSec>) -> Vec<DurationSec>`: sort
  in ascending order and return the sorted `Vec`.

<!-- course:exercise 37-standard-traits/2-from-ord-and-add -->

### Exercise 3: Fix Adding a Custom Struct (`E0369`)

This starter fails to compile with error `E0369` because `Point` does not
implement `std::ops::Add`, so `a + b` is rejected. Run
`cargo check -p x37-3-e0369-fix-add-operator`, read the compiler error, and
implement `std::ops::Add for Point` so `shift_point` compiles cleanly.

<!-- course:exercise 37-standard-traits/3-e0369-fix-add-operator -->
