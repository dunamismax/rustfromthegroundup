# Lesson 33: Iterators

> **What you'll learn:** the `Iterator` trait and its associated type `Item`, implementing `next(&mut self)` on custom structs, how `for` loops desugar to `IntoIterator` and `.next()`, and contrasting `.iter()`, `.iter_mut()`, and `.into_iter()`.
>
> **Before you start:** [Lesson 22: `Option`](22-option.md), [Lesson 24: Vectors](24-vectors.md), and [Lesson 30: Traits](30-traits.md).

You have been writing `for` loops over ranges, slices, `String::chars()`, and
vectors since Part 1. Every one of them runs on the same foundation: Rust's
**`Iterator`** trait.

## From a Concrete Stepper to `Iterator`

Any sequence producer needs just two things: some internal state (where we are
in the sequence) and a method that returns `Some(value)` until the sequence
runs out, then `None`. Rust captures that exact pattern in one standard trait:

```rust,noplayground
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

- `type Item;` is an **associated type**: each `impl Iterator for MyType` block
  names the single item type that iterator yields (`type Item = u32;`).
- `fn next(&mut self)` mutates the iterator to advance one step, which is why
  calling `.next()` directly requires `let mut iter = ...;`.

Once your struct implements `Iterator` (like `Countdown` and `StepRange` in
this lesson), it works immediately with `for` loops and with any generic
function bounded by `I: Iterator<Item = ...>`.

## What a `for` Loop Really Does

A `for` loop is syntax sugar. When you write:

```rust,noplayground
for item in source {
    // body
}
```

the compiler expands it into:

```rust,noplayground
let mut iter = IntoIterator::into_iter(source);
while let Some(item) = iter.next() {
    // body
}
```

Every `Iterator` automatically implements `IntoIterator` (returning itself).
Collections like `Vec<T>` provide three iterator methods matching the three
`for` loop forms from [Lesson 24](24-vectors.md):

| Method | Equivalent `for` loop | Item yielded | Collection after loop |
| --- | --- | --- | --- |
| `v.iter()` | `for x in &v` | `&T` | Still usable |
| `v.iter_mut()` | `for x in &mut v` | `&mut T` | Still usable (mutated in place) |
| `v.into_iter()` | `for x in v` | `T` | Moved (consumed) |

## Full Source

```rust,noplayground
{{#include ../../lessons/33-iterators/src/main.rs}}
```

## Run It

```sh
cargo run -p l33-iterators
```

You should see:

```text
Concrete counter via take_next: [3, 2, 1]
Countdown via Iterator + for: [3, 2, 1]
StepRange(2..12, step 3): [2, 5, 8, 11]
Manual .next() on slice: Some(10), Some(20), None
Sum of Countdown(4): 10
Sum of 1..=4: 10
```

Run the lesson's tests with:

```sh
cargo test -p l33-iterators
```

## Check Yourself

<!-- course:quiz 33-iterators -->

## Try It Yourself

### Exercise 1: Build a `Countdown` Iterator

Implement `Iterator` (with `type Item = u32`) for `Countdown` so it yields
`start, start - 1, ..., 1` and then `None`, plus a helper:
- `Countdown::new(start: u32) -> Self`
- `impl Iterator for Countdown`
- `drain_countdown(start: u32) -> Vec<u32>`: collect all values from
  `Countdown::new(start)` using a `for` loop.

<!-- course:exercise 33-iterators/1-countdown-iterator -->

### Exercise 2: A `StepRange` Iterator

Implement `StepRange::new(start: i32, end: i32, step: i32)` and
`impl Iterator for StepRange` (`type Item = i32`):
- Yield `start`, `start + step`, `start + 2 * step`, ... while the current
  value is strictly less than `end`.
- If `step <= 0` or `start >= end`, return `None` immediately.

<!-- course:exercise 33-iterators/2-step-range-iterator -->

### Exercise 3: Generic Consumers Over `Iterator`

Implement two generic functions that work on ANY `I: Iterator`:
- `first_two<I: Iterator>(mut iter: I) -> (Option<I::Item>, Option<I::Item>)`:
  pull the first two items from `iter` by calling `.next()` directly and
  return them as a tuple.
- `count_manual<I: Iterator>(iter: I) -> usize`: count how many items
  `iter` yields using a `for` loop.

<!-- course:exercise 33-iterators/3-manual-next-and-generic-iter -->
