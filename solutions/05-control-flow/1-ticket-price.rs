//! # Exercise 1: Ticket Price Tiers
//!
//! Implement `ticket_price` using an `if` / `else if` / `else` expression:
//! ages strictly under `12` pay `8`, ages from `12` through `64` pay `15`, and
//! ages `65` and older pay `10`.

pub fn ticket_price(age: u8) -> u32 {
    // Every branch evaluates to a `u32`, so the whole `if` expression returns
    // the ticket price directly with no `return` keyword needed.
    if age < 12 {
        8
    } else if age <= 64 {
        15
    } else {
        10
    }
}
