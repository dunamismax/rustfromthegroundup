//! # Exercise 2: Block Expression Checkout
//!
//! Implement `checkout_total` by computing `subtotal` inside a `{ ... }` block
//! expression (`price_cents - discount_cents`), then returning
//! `subtotal + tax_cents`.

pub fn checkout_total(price_cents: i32, discount_cents: i32, tax_cents: i32) -> i32 {
    // The block evaluates to its final expression (no semicolon) and binds to `subtotal`.
    let subtotal = {
        let base = price_cents;
        base - discount_cents
    };
    subtotal + tax_cents
}
