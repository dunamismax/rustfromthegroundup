//! # Exercise 2: Borrowed Trait Objects (`&dyn Priced`)
//!
//! Implement two functions that accept a slice of borrowed trait objects
//! (`&[&dyn Priced]`) without allocating on the heap:
//! - `total_cents(items: &[&dyn Priced]) -> u32`: return the sum of
//!   `item.price_cents()` for all items (`0` for an empty slice).
//! - `most_expensive_cents(items: &[&dyn Priced]) -> Option<u32>`: return the
//!   largest `price_cents()` value, or `None` if `items` is empty.

pub trait Priced {
    fn price_cents(&self) -> u32;
}

pub fn total_cents(items: &[&dyn Priced]) -> u32 {
    let _ = items;
    todo!()
}

pub fn most_expensive_cents(items: &[&dyn Priced]) -> Option<u32> {
    let _ = items;
    todo!()
}
