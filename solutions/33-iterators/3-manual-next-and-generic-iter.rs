//! # Exercise 3: Generic Consumers Over `Iterator`
//!
//! Implement two generic functions that work on ANY `I: Iterator`:
//! - `first_two<I: Iterator>(mut iter: I) -> (Option<I::Item>, Option<I::Item>)`:
//!   pull the first two items from `iter` by calling `.next()` directly and
//!   return them as a tuple.
//! - `count_manual<I: Iterator>(iter: I) -> usize`: count how many items
//!   `iter` yields using a `for` loop.

pub fn first_two<I: Iterator>(mut iter: I) -> (Option<I::Item>, Option<I::Item>) {
    // Each `.next()` call advances `iter` by one step.
    let first = iter.next();
    let second = iter.next();
    (first, second)
}

pub fn count_manual<I: Iterator>(iter: I) -> usize {
    // Every `Iterator` implements `IntoIterator`, so `for` drives `.next()` for us.
    let mut total = 0;
    for _ in iter {
        total += 1;
    }
    total
}
