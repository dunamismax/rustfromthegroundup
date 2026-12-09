//! # Lesson 37: Standard Traits
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Plugging custom types into Rust's standard library traits: `Display`,
//! `Default`, `From` and `Into`, `PartialEq`/`Eq`/`PartialOrd`/`Ord`/`Hash`,
//! operator overloading with `std::ops::Add`, and why adding a type without
//! `Add` fails with `E0369`.
//!
//! Run it with: `cargo run -p l37-standard-traits`

use std::collections::HashMap;
use std::fmt;
use std::ops::Add;

// --- LESSON START ---

// --- Part 1: Concrete Methods First, Then Standard Traits ---
//
// Suppose we define two small value types: `Money` (stored in integer cents to
// avoid floating-point rounding bugs) and `Vec2` (a 2D integer vector).
// You can always write plain concrete methods like `format_dollars` or
// `add_vec`, but implementing Rust's standard traits lets your types work
// directly with `{}` formatting, `..Default::default()`, `.into()`, `==`,
// `.sort()`, `HashMap` keys, and `+`!
//
// Here we derive the comparison and hashing traits:
// - `PartialEq` / `Eq`: enables `==` and `!=`. (`Eq` promises reflexivity:
//   every value equals itself; floats like `f64` only implement `PartialEq`
//   because `NaN != NaN`.)
// - `PartialOrd` / `Ord`: enables `<`, `>`, and `.sort()`.
// - `Hash`: lets `Money` serve as a `HashMap` key (must agree with `Eq`).
// - `Default`: initializes `cents` to `0` (`Money::default()`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Money {
    cents: i64,
}

impl Money {
    fn from_cents_concrete(cents: i64) -> Self {
        Self { cents }
    }

    fn format_dollars_concrete(self) -> String {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs();
        format!("{sign}${}.{:02}", abs / 100, abs % 100)
    }
}

// --- Part 2: `Display` (User-Facing Formatting) ---
//
// `Debug` (`{:?}`) is for programmers and can be derived. `Display` (`{}`) is
// for end users and is always written by hand. Implementing `Display` also
// gives your type `.to_string()` automatically via a BLANKET IMPLEMENTATION in
// the standard library!
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs();
        write!(f, "{sign}${}.{:02}", abs / 100, abs % 100)
    }
}

// --- Part 3: `From` and `Into` (Infallible Conversions) ---
//
// Implement `From<Source> for Target` for lossless, infallible conversions.
// A standard-library blanket implementation automatically provides
// `Into<Target> for Source` whenever `Target: From<Source>` -- so ALWAYS
// implement `From`, never `Into` directly!
impl From<i64> for Money {
    fn from(cents: i64) -> Self {
        Self { cents }
    }
}

// Accepting `impl Into<Money>` lets callers pass EITHER a `Money` OR a plain
// `i64` cent amount cleanly.
fn combine_money(a: impl Into<Money>, b: impl Into<Money>) -> Money {
    Money {
        cents: a.into().cents + b.into().cents,
    }
}

// --- Part 4: Operator Overloading With `std::ops::Add` ---
//
// Writing `a + b` on a custom type that does not implement `Add` fails with
// `E0369`. OPERATOR OVERLOADING in Rust works by implementing the operator
// traits in `std::ops` (such as `Add`, `Sub`, `Mul`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Vec2 {
    x: i32,
    y: i32,
}

impl Vec2 {
    fn add_concrete(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

fn sorted_price_labels(mut prices: Vec<Money>) -> Vec<String> {
    prices.sort();
    prices.iter().map(Money::to_string).collect()
}

fn main() {
    // 1. Concrete methods first.
    let meal = Money::from_cents_concrete(1250);
    let a = Vec2 { x: 1, y: 2 };
    let b = Vec2 { x: 3, y: 4 };
    println!(
        "Concrete format: {}, concrete add: {:?}",
        meal.format_dollars_concrete(),
        a.add_concrete(b)
    );

    // 2. `Display` formatting (`{}`).
    let refund = Money::from(-75);
    println!("Display: {meal} and {refund}");

    // 3. `Default`.
    let zero = Money::default();
    println!("Default money: {zero}");

    // 4. `From` and `Into` (blanket implementation).
    let item_a: Money = 325.into();
    let item_b = Money::from(175);
    let total = combine_money(item_a, item_b);
    println!("From/Into: {item_a} + {item_b} = {total}");

    // 5. `Ord` enables `.sort()`, and `Eq + Hash` enables `HashMap` keys.
    let labels = sorted_price_labels(vec![meal, item_a, Money::from(99)]);
    println!("Sorted prices: {labels:?}");

    let mut counts: HashMap<Money, u32> = HashMap::new();
    *counts.entry(item_a).or_insert(0) += 2;
    println!("HashMap lookup for {item_a}: {:?}", counts.get(&item_a));

    // 6. Operator overloading with `+` (`std::ops::Add`).
    let sum = a + b;
    println!("Operator + on Vec2: {a} + {b} = {sum}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Implement `std::fmt::Display` for user-facing `{}` output (which also
//   grants `.to_string()` via a blanket implementation).
// - Derive or implement `Default` to provide a sensible zero/starting value
//   usable with `Type::default()` and `..Default::default()`.
// - Implement `From<A> for B` for infallible conversions and get `Into<B> for A`
//   automatically.
// - Derive `PartialEq`/`Eq`/`PartialOrd`/`Ord`/`Hash` to unlock `==`, `<`,
//   `.sort()`, and `HashMap` keys.
// - Implement `std::ops::Add` (and sibling `std::ops` traits) to overload `+`
//   for custom types; using `+` without `Add` fails with `E0369`.

// Automated tests (`cargo test -p l37-standard-traits`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{Money, Vec2, combine_money, sorted_price_labels};

    #[test]
    fn display_default_and_from_into_work_on_money() {
        assert_eq!(Money::default().to_string(), "$0.00");
        assert_eq!(Money::from(505).to_string(), "$5.05");
        assert_eq!(Money::from(-75).to_string(), "-$0.75");

        let a: Money = 250.into();
        assert_eq!(combine_money(a, 150), Money::from(400));
    }

    #[test]
    fn ord_and_hash_support_sorting_and_hashmap_keys() {
        let sorted = sorted_price_labels(vec![Money::from(500), Money::from(50), Money::from(200)]);
        assert_eq!(
            sorted,
            vec![
                String::from("$0.50"),
                String::from("$2.00"),
                String::from("$5.00"),
            ]
        );

        let mut map = HashMap::new();
        map.insert(Money::from(100), "dollar");
        assert_eq!(map.get(&Money::from(100)), Some(&"dollar"));
    }

    #[test]
    fn vec2_add_matches_concrete_add_and_displays_cleanly() {
        let v1 = Vec2 { x: 2, y: -3 };
        let v2 = Vec2 { x: 5, y: 10 };
        assert_eq!(v1 + v2, v1.add_concrete(v2));
        assert_eq!((v1 + v2).to_string(), "(7, 7)");
    }
}
