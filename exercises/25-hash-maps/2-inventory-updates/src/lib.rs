//! # Exercise 2: Inventory Stock Tracking
//!
//! Implement two functions operating on a `HashMap<String, u32>`:
//! - `restock(stock: &mut HashMap<String, u32>, item: &str, amount: u32)`:
//!   add `amount` to `item`'s count (inserting it starting at `0` if absent).
//! - `take_item(stock: &mut HashMap<String, u32>, item: &str, amount: u32) -> Result<u32, String>`:
//!   look up `item` with `.get_mut(item)`. Return `Err` if `item` is missing
//!   or its current count is less than `amount`; otherwise subtract `amount`
//!   and return `Ok(remaining)`.

use std::collections::HashMap;

pub fn restock(stock: &mut HashMap<String, u32>, item: &str, amount: u32) {
    let _ = (stock, item, amount);
    todo!()
}

pub fn take_item(stock: &mut HashMap<String, u32>, item: &str, amount: u32) -> Result<u32, String> {
    let _ = (stock, item, amount);
    todo!()
}
