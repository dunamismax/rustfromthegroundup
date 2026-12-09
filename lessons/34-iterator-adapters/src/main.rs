//! # Lesson 34: Iterator Adapters
//!
//! Part 4: Abstraction. First published 2026-12-09.
//!
//! Chaining lazy iterator adapters (`map`, `filter`, `enumerate`, `zip`),
//! driving pipelines with consuming adapters (`fold`, `collect`, `sum`,
//! `count`), proving laziness, and rewriting three loops from earlier lessons
//! as equivalent iterator chains.
//!
//! Run it with: `cargo run -p l34-iterator-adapters`

// --- LESSON START ---

// --- Part 1: Laziness, Iterator Adapters, and Consuming Adapters ---
//
// In Lesson 33, you implemented `Iterator::next`. Because `Iterator` provides
// dozens of default methods built on top of `next`, every iterator gets a rich
// toolkit for free:
//
// - An ITERATOR ADAPTER (such as `.map(...)`, `.filter(...)`, `.enumerate()`,
//   `.zip(...)`) wraps an iterator and returns a NEW iterator without doing
//   any work yet. This is LAZY EVALUATION.
// - A CONSUMING ADAPTER (such as `.collect()`, `.fold(...)`, `.sum()`,
//   `.count()`) actually pulls items through `.next()` until the chain ends.
//
// This function proves laziness directly: creating `.map(...)` runs the
// closure ZERO times until `.collect()` consumes the iterator.
fn demonstrate_laziness(nums: &[i32]) -> (usize, usize, Vec<i32>) {
    let mut calls = 0;

    // Build a lazy adapter without consuming it yet.
    {
        let _unconsumed = nums.iter().map(|&n| {
            calls += 1;
            n * 2
        });
    }
    let before_collect = calls;

    // Now consume an identical pipeline with `.collect()`.
    let doubled: Vec<i32> = nums
        .iter()
        .map(|&n| {
            calls += 1;
            n * 2
        })
        .collect();
    let after_collect = calls;

    (before_collect, after_collect, doubled)
}

// --- Part 2: `enumerate`, `zip`, and `fold` ---
//
// `.enumerate()` pairs each item with its zero-based `usize` index: `(i, item)`.
fn numbered_items(items: &[&str]) -> Vec<String> {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| format!("{}. {item}", index + 1))
        .collect()
}

// `.zip(other)` pairs items from two iterators one by one and stops as soon as
// EITHER iterator runs out. `.sum()` is a consuming adapter that totals items.
fn dot_product(left: &[i32], right: &[i32]) -> i32 {
    left.iter().zip(right.iter()).map(|(&a, &b)| a * b).sum()
}

// `.fold(init, |acc, item| ...)` reduces any sequence down to one accumulated
// value starting from `init` -- ideal when a simple `.sum()` is not enough,
// such as combining base-10 digits `[4, 2, 7]` into `427`.
fn digits_to_number(digits: &[u32]) -> u32 {
    digits.iter().fold(0, |acc, &digit| acc * 10 + digit)
}

// --- Part 3: Rewriting Three Loops From Earlier Lessons ---
//
// Iterator chains compile down to tight loops with no intermediate allocations
// (monomorphization + inlining). Let's rewrite three real loops from earlier
// lessons side by side and verify with tests that both versions always agree!

// Rewrite 1 (from Lesson 5: Control Flow) -- sum every even number in `1..=limit`.
fn sum_evens_loop(limit: u32) -> u32 {
    let mut sum = 0;
    for n in 1..=limit {
        if n % 2 == 0 {
            sum += n;
        }
    }
    sum
}

fn sum_evens_iter(limit: u32) -> u32 {
    (1..=limit).filter(|n| n % 2 == 0).sum()
}

// Rewrite 2 (from Lesson 8: Tuples and Arrays) -- count scores >= `min_score`.
fn count_passing_loop(scores: &[u32], min_score: u32) -> usize {
    let mut passing = 0;
    for &score in scores {
        if score >= min_score {
            passing += 1;
        }
    }
    passing
}

fn count_passing_iter(scores: &[u32], min_score: u32) -> usize {
    scores.iter().filter(|&&score| score >= min_score).count()
}

// Rewrite 3 (from Lesson 24: Vectors) -- keep only positive integers in a `Vec`.
fn keep_positive_loop(raw: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for &value in raw {
        if value > 0 {
            out.push(value);
        }
    }
    out
}

fn keep_positive_iter(raw: &[i32]) -> Vec<i32> {
    // `.copied()` turns `&i32` into `i32` cheaply because `i32` is `Copy`.
    raw.iter().copied().filter(|&value| value > 0).collect()
}

fn main() {
    // 1. Laziness in action.
    let (before, after, doubled) = demonstrate_laziness(&[1, 2, 3]);
    println!(
        "Laziness check: calls before collect = {before}, after collect = {after}, doubled = {doubled:?}"
    );

    // 2. `enumerate`, `zip`, and `fold`.
    let tools = ["rust", "cargo", "clippy"];
    println!("Numbered items: {:?}", numbered_items(&tools));
    println!(
        "Zipped dot product: {}",
        dot_product(&[1, 2, 3], &[4, 5, 6])
    );
    println!("Folded digits [4, 2, 7]: {}", digits_to_number(&[4, 2, 7]));

    // 3. Comparing our earlier loops with their iterator-chain rewrites.
    println!(
        "Rewrite 1 (Lesson 5 sum evens 1..=10): loop={}, iter={}",
        sum_evens_loop(10),
        sum_evens_iter(10)
    );

    let scores = [55, 70, 82, 69, 95];
    println!(
        "Rewrite 2 (Lesson 8 passing >= 70): loop={}, iter={}",
        count_passing_loop(&scores, 70),
        count_passing_iter(&scores, 70)
    );

    let raw = [42, -5, 0, 18, 35];
    println!(
        "Rewrite 3 (Lesson 24 keep positive): loop={:?}, iter={:?}",
        keep_positive_loop(&raw),
        keep_positive_iter(&raw)
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Iterator adapters (`map`, `filter`, `enumerate`, `zip`, `copied`) are lazy:
//   they return a new iterator and do zero work until consumed.
// - Consuming adapters (`collect`, `fold`, `sum`, `count`) drive `.next()` to
//   produce a final collection or value.
// - `zip` pairs elements from two iterators and stops at the shorter one;
//   `enumerate` pairs each element with its zero-based index.
// - `fold(init, |acc, item| ...)` accumulates any sequence down to one value.
// - Clear iterator chains replace verbose push/accumulate loops with zero extra
//   allocations or runtime cost.

// Automated tests (`cargo test -p l34-iterator-adapters`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        count_passing_iter, count_passing_loop, demonstrate_laziness, digits_to_number,
        dot_product, keep_positive_iter, keep_positive_loop, numbered_items, sum_evens_iter,
        sum_evens_loop,
    };

    #[test]
    fn laziness_runs_closure_only_when_consumed() {
        let (before, after, doubled) = demonstrate_laziness(&[2, 4, 6]);
        assert_eq!(before, 0);
        assert_eq!(after, 3);
        assert_eq!(doubled, vec![4, 8, 12]);
    }

    #[test]
    fn enumerate_zip_and_fold_helpers_work() {
        assert_eq!(
            numbered_items(&["a", "b"]),
            vec![String::from("1. a"), String::from("2. b")]
        );
        assert_eq!(numbered_items(&[]), Vec::<String>::new());

        // `zip` stops at the shorter slice.
        assert_eq!(dot_product(&[2, 3, 99], &[4, 5]), 23);
        assert_eq!(dot_product(&[], &[1, 2]), 0);

        assert_eq!(digits_to_number(&[4, 2, 7]), 427);
        assert_eq!(digits_to_number(&[]), 0);
    }

    #[test]
    fn rewritten_iterator_chains_agree_with_earlier_loops() {
        // Rewrite 1: Lesson 5 even-number sum.
        for limit in [0, 1, 2, 7, 10, 25] {
            assert_eq!(sum_evens_loop(limit), sum_evens_iter(limit));
        }

        // Rewrite 2: Lesson 8 passing-score counter.
        let score_cases: &[(&[u32], u32)] =
            &[(&[], 70), (&[69, 70, 71, 100], 70), (&[10, 20, 30], 50)];
        for &(scores, min) in score_cases {
            assert_eq!(
                count_passing_loop(scores, min),
                count_passing_iter(scores, min)
            );
        }

        // Rewrite 3: Lesson 24 keep-positive filter.
        let raw_cases: &[&[i32]] = &[&[], &[-3, 0, -1], &[4, -2, 0, 9, 1]];
        for &raw in raw_cases {
            assert_eq!(keep_positive_loop(raw), keep_positive_iter(raw));
        }
    }
}
