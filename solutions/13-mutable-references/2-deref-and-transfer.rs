//! # Exercise 2: Dereference and Update Numbers
//!
//! Implement two functions that use `*` to read and write through `&mut`:
//! - `increment_capped(counter: &mut u32, max_value: u32) -> bool`: if
//!   `*counter < max_value`, add `1` to `*counter` and return `true`;
//!   otherwise leave `*counter` unchanged and return `false`.
//! - `transfer(from: &mut i32, to: &mut i32, amount: i32) -> bool`: if
//!   `amount > 0` and `*from >= amount`, subtract `amount` from `*from`, add
//!   `amount` to `*to`, and return `true`; otherwise leave both unchanged and
//!   return `false`.

pub fn increment_capped(counter: &mut u32, max_value: u32) -> bool {
    if *counter < max_value {
        *counter += 1;
        true
    } else {
        false
    }
}

pub fn transfer(from: &mut i32, to: &mut i32, amount: i32) -> bool {
    // Two distinct owners can each be borrowed mutably at the same time
    // because the borrow checker guarantees `from` and `to` do not alias.
    if amount > 0 && *from >= amount {
        *from -= amount;
        *to += amount;
        true
    } else {
        false
    }
}
