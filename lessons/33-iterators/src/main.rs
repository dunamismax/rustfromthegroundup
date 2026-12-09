//! # Lesson 33: Iterators
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Understanding the `Iterator` trait and associated types, implementing
//! `next(&mut self)` on custom structs, how `for` loops desugar to
//! `IntoIterator` and `while let Some(item) = iter.next()`, and contrasting
//! `.iter()`, `.iter_mut()`, and `.into_iter()`.
//!
//! Run it with: `cargo run -p l33-iterators`

// --- LESSON START ---

// --- Part 1: A Concrete Stepper First ---
//
// Before using Rust's `Iterator` trait, picture how ANY sequence producer
// works: a small struct holds its current position and exposes a method that
// hands back `Some(next_value)` until the sequence ends, then returns `None`.
struct PlainCountdown {
    current: u32,
}

impl PlainCountdown {
    fn new(start: u32) -> Self {
        Self { current: start }
    }

    fn take_next(&mut self) -> Option<u32> {
        if self.current == 0 {
            None
        } else {
            let value = self.current;
            self.current -= 1;
            Some(value)
        }
    }
}

// You can drive `PlainCountdown` manually with `while let Some(n) = ...`,
// but a `for` loop does not know about our custom `take_next` method.
fn drain_plain(start: u32) -> Vec<u32> {
    let mut counter = PlainCountdown::new(start);
    let mut out = Vec::new();
    while let Some(n) = counter.take_next() {
        out.push(n);
    }
    out
}

// --- Part 2: The `Iterator` Trait and Associated Types ---
//
// Rust standardizes that exact pattern in one trait (already in the prelude):
//
//   trait Iterator {
//       type Item;
//       fn next(&mut self) -> Option<Self::Item>;
//   }
//
// An ITERATOR is any type implementing `Iterator`. Notice `type Item;` inside
// the trait: it is an ASSOCIATED TYPE -- a placeholder type chosen once by
// each `impl Iterator for MyType` block (so `Countdown` produces `u32`, while
// another iterator might produce `&str` or `char`).
struct Countdown {
    current: u32,
}

impl Countdown {
    fn new(start: u32) -> Self {
        Self { current: start }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current == 0 {
            None
        } else {
            let value = self.current;
            self.current -= 1;
            Some(value)
        }
    }
}

// Here is a second custom iterator: stepping from `start` up to (but not
// including) `end` by `step`. Guarding against `step <= 0` guarantees it never
// loops forever.
struct StepRange {
    current: i32,
    end: i32,
    step: i32,
}

impl StepRange {
    fn new(start: i32, end: i32, step: i32) -> Self {
        Self {
            current: start,
            end,
            step,
        }
    }
}

impl Iterator for StepRange {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.step <= 0 || self.current >= self.end {
            return None;
        }
        let value = self.current;
        // `saturating_add` prevents integer overflow on large steps.
        self.current = self.current.saturating_add(self.step);
        Some(value)
    }
}

// --- Part 3: What a `for` Loop Really Does ---
//
// Whenever you write:
//
//   for item in source {
//       ...
//   }
//
// Rust expands it behind the scenes into:
//
//   let mut iter = IntoIterator::into_iter(source);
//   while let Some(item) = iter.next() {
//       ...
//   }
//
// Every `Iterator` automatically implements `IntoIterator` (returning itself),
// which is why `for n in Countdown::new(3)` works right away!
//
// Collections like `Vec<T>` offer three ways to create an iterator:
// - `v.iter()`      -> yields `&T` (shared references; `v` stays usable)
// - `v.iter_mut()`  -> yields `&mut T` (mutable references; edits in place)
// - `v.into_iter()` -> yields `T` (owned values; consumes `v`)
//
// Generic functions can accept ANY `Iterator` yielding a given `Item` type.
// Because every `Iterator` implements `IntoIterator`, `for n in iter` drives
// `iter.next()` until it returns `None`.
fn sum_u32<I: Iterator<Item = u32>>(iter: I) -> u32 {
    let mut total = 0;
    for n in iter {
        total += n;
    }
    total
}

fn collect_countdown(start: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for n in Countdown::new(start) {
        out.push(n);
    }
    out
}

fn collect_steps(start: i32, end: i32, step: i32) -> Vec<i32> {
    let mut out = Vec::new();
    for n in StepRange::new(start, end, step) {
        out.push(n);
    }
    out
}

fn main() {
    // 1. Concrete stepper without `Iterator`.
    println!("Concrete counter via take_next: {:?}", drain_plain(3));

    // 2. Custom `Iterator` types plug straight into `for` loops!
    println!("Countdown via Iterator + for: {:?}", collect_countdown(3));
    println!("StepRange(2..12, step 3): {:?}", collect_steps(2, 12, 3));

    // 3. Stepping through a slice iterator manually with `.next()`.
    //    Notice `iter` must be `mut` because `.next(&mut self)` advances it.
    let pair = [10, 20];
    let mut iter = pair.iter();
    let first = iter.next();
    let second = iter.next();
    let third = iter.next();
    println!("Manual .next() on slice: {first:?}, {second:?}, {third:?}");

    // 4. One generic `sum_u32` function works on our `Countdown` AND on Rust's
    //    built-in range `1..=4` because both implement `Iterator<Item = u32>`!
    println!("Sum of Countdown(4): {}", sum_u32(Countdown::new(4)));
    println!("Sum of 1..=4: {}", sum_u32(1..=4));
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - The `Iterator` trait requires one associated type (`type Item`) and one
//   method: `fn next(&mut self) -> Option<Self::Item>`.
// - Calling `.next()` requires a `mut` iterator because each step mutates the
//   iterator's internal state.
// - A `for` loop is syntax sugar for `IntoIterator::into_iter` followed by
//   `while let Some(x) = iter.next()`.
// - On collections, `.iter()` yields `&T`, `.iter_mut()` yields `&mut T`, and
//   `.into_iter()` yields owned `T` (consuming the collection).
// - Generic bounds like `I: Iterator<Item = u32>` let one function consume any
//   built-in or custom iterator producing `u32`.

// Automated tests (`cargo test -p l33-iterators`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{Countdown, StepRange, collect_countdown, collect_steps, drain_plain, sum_u32};

    #[test]
    fn plain_and_iterator_countdowns_agree() {
        assert_eq!(drain_plain(3), vec![3, 2, 1]);
        assert_eq!(collect_countdown(3), vec![3, 2, 1]);
        assert_eq!(collect_countdown(0), Vec::<u32>::new());

        let mut c = Countdown::new(1);
        assert_eq!(c.next(), Some(1));
        assert_eq!(c.next(), None);
        assert_eq!(c.next(), None);
    }

    #[test]
    fn step_range_handles_valid_empty_and_non_positive_steps() {
        assert_eq!(collect_steps(0, 10, 3), vec![0, 3, 6, 9]);
        assert_eq!(collect_steps(5, 5, 1), Vec::<i32>::new());
        assert_eq!(collect_steps(10, 2, 1), Vec::<i32>::new());
        assert_eq!(collect_steps(0, 10, 0), Vec::<i32>::new());
        assert_eq!(collect_steps(0, 10, -2), Vec::<i32>::new());

        let mut step = StepRange::new(1, 4, 2);
        assert_eq!(step.next(), Some(1));
        assert_eq!(step.next(), Some(3));
        assert_eq!(step.next(), None);
    }

    #[test]
    fn generic_sum_u32_works_on_custom_and_builtin_iterators() {
        assert_eq!(sum_u32(Countdown::new(5)), 15);
        assert_eq!(sum_u32(1..=5), 15);
        assert_eq!(sum_u32(Countdown::new(0)), 0);
    }
}
