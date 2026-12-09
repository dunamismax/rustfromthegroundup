//! # Exercise 3: Generic Consumers Over `Iterator`
//!
//! Implement two generic functions that work on ANY `I: Iterator`:
//! - `first_two<I: Iterator>(mut iter: I) -> (Option<I::Item>, Option<I::Item>)`:
//!   pull the first two items from `iter` by calling `.next()` directly and
//!   return them as a tuple.
//! - `count_manual<I: Iterator>(iter: I) -> usize`: count how many items
//!   `iter` yields using a `for` loop.

pub fn first_two<I: Iterator>(mut iter: I) -> (Option<I::Item>, Option<I::Item>) {
    let _ = &mut iter;
    todo!()
}

pub fn count_manual<I: Iterator>(iter: I) -> usize {
    let _ = iter;
    todo!()
}
