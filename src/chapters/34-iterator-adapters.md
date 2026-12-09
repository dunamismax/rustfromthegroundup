# Lesson 34: Iterator Adapters

> **What you'll learn:** building lazy data-processing pipelines with `map`, `filter`, `enumerate`, `zip`, `fold`, and `collect`, understanding why iterator adapters do zero work until consumed, and rewriting loops from earlier lessons as clean iterator chains.
>
> **Before you start:** [Lesson 32: Closures](32-closures.md) and [Lesson 33: Iterators](33-iterators.md).

Because [Lesson 33](33-iterators.md)'s `Iterator` trait defines dozens of
default methods on top of `next()`, any iterator immediately gains a composable
set of building blocks.

## Lazy Iterator Adapters vs Consuming Adapters

Iterator methods fall into two groups:

- **Iterator adapters** (`map`, `filter`, `enumerate`, `zip`, `copied`) take an
  iterator and return a new iterator. They use **lazy evaluation**: chaining
  them builds a pipeline struct without executing any closures yet.
- **Consuming adapters** (`collect`, `fold`, `sum`, `count`, or a `for` loop)
  repeatedly call `.next()` to pull values through the pipeline and produce a
  final result.

If you create `.map(...)` and never consume it, its closure runs zero times!

## The Core Six Methods

| Method | Kind | What it does |
| --- | --- | --- |
| `.map(f)` | Adapter | Transforms each item with closure `f` |
| `.filter(pred)` | Adapter | Keeps only items where `pred(&item)` is `true` |
| `.enumerate()` | Adapter | Pairs each item with its zero-based index: `(usize, Item)` |
| `.zip(other)` | Adapter | Pairs items from two iterators, stopping at the shorter one |
| `.fold(init, f)` | Consumer | Reduces all items into a single value starting from `init` |
| `.collect()` | Consumer | Gathers items into a collection (such as `Vec<T>`) |

When iterating over a slice of `Copy` values like `&[i32]`, `.copied()` turns
`&i32` into `i32` cleanly before `.filter(...)` or `.collect()`.

## Rewriting Earlier Loops

Because Rust monomorphizes and inlines iterator chains, they compile down to
the same tight loops as hand-written `for` loops with no temporary intermediate
vectors. This lesson rewrites three loops from earlier parts side by side and
proves with tests that both versions match:

1. **Lesson 5 (`sum_evens`):** `(1..=limit).filter(|n| n % 2 == 0).sum()`
2. **Lesson 8 (`count_passing`):** `scores.iter().filter(|&&score| score >= min_score).count()`
3. **Lesson 24 (`keep_positive`):** `raw.iter().copied().filter(|&value| value > 0).collect()`

## Full Source

```rust,noplayground
{{#include ../../lessons/34-iterator-adapters/src/main.rs}}
```

## Run It

```sh
cargo run -p l34-iterator-adapters
```

You should see:

```text
Laziness check: calls before collect = 0, after collect = 3, doubled = [2, 4, 6]
Numbered items: ["1. rust", "2. cargo", "3. clippy"]
Zipped dot product: 32
Folded digits [4, 2, 7]: 427
Rewrite 1 (Lesson 5 sum evens 1..=10): loop=30, iter=30
Rewrite 2 (Lesson 8 passing >= 70): loop=3, iter=3
Rewrite 3 (Lesson 24 keep positive): loop=[42, 18, 35], iter=[42, 18, 35]
```

Run the lesson's tests with:

```sh
cargo test -p l34-iterator-adapters
```

## Check Yourself

<!-- course:quiz 34-iterator-adapters -->

## Try It Yourself

### Exercise 1: Filtering and Mapping Pipelines

Implement two functions using iterator chains (`iter`, `filter`, `map`,
`collect`):
- `squares_of_evens(nums: &[i32]) -> Vec<i32>`: keep only even numbers from
  `nums` and return a `Vec<i32>` of their squares (`n * n`).
- `long_uppercase(words: &[&str], min_len: usize) -> Vec<String>`: keep
  words whose byte length is at least `min_len` and return their uppercase
  forms via `.to_uppercase()`.

<!-- course:exercise 34-iterator-adapters/1-filter-map-collect -->

### Exercise 2: Indexing With `enumerate` and Pairing With `zip`

Implement two functions:
- `numbered_list(items: &[&str]) -> Vec<String>`: format each item as
  `"1. item"`, `"2. item"`, ... (1-based numbering) using `.enumerate()`.
- `pair_scores(names: &[&str], scores: &[u32]) -> Vec<String>`: pair each
  name with its matching score using `.zip()` and format as `"name: score"`,
  stopping at the shorter slice.

<!-- course:exercise 34-iterator-adapters/2-enumerate-and-zip -->

### Exercise 3: Reducing Sequences With `fold`

Implement two functions using `.fold(...)`:
- `digits_to_number(digits: &[u32]) -> u32`: combine base-10 digits (such
  as `&[4, 2, 7]`) into a single `u32` (`427`), returning `0` for an empty
  slice.
- `longest_word_len(text: &str) -> usize`: split `text` on whitespace
  (`split_whitespace`) and return the byte length of the longest word, or
  `0` if `text` has no words.

<!-- course:exercise 34-iterator-adapters/3-fold-accumulators -->
