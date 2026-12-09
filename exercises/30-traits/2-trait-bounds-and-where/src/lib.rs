//! # Exercise 2: Trait Bounds, `impl Trait`, and `where` Clauses
//!
//! Implement three generic helper functions over the `Describable` trait:
//! - `banner(item: &impl Describable) -> String`: return
//!   `format!("*** {} ***", item.describe())`.
//! - `pair_report<T: Describable>(first: &T, second: &T) -> String`: return
//!   `format!("{} + {}", first.describe(), second.describe())`.
//! - `inspect<T>(item: &T) -> String where T: Describable + std::fmt::Debug`:
//!   return `format!("{item:?} -> {}", item.describe())`.

pub trait Describable {
    fn describe(&self) -> String;
}

pub fn banner(item: &impl Describable) -> String {
    let _ = item;
    todo!()
}

pub fn pair_report<T: Describable>(first: &T, second: &T) -> String {
    let _ = (first, second);
    todo!()
}

pub fn inspect<T>(item: &T) -> String
where
    T: Describable + std::fmt::Debug,
{
    let _ = item;
    todo!()
}
