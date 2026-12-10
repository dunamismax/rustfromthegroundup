//! # Exercise 2: Clean Option Pipeline
//!
//! Implement `parse_positive_port` using `Option` combinators instead of
//! nested `match` blocks: trim `raw`, parse it as a `u16`, and return
//! `Some(port)` only when `port > 0` (otherwise `None`).

#[must_use]
pub fn parse_positive_port(_raw: Option<&str>) -> Option<u16> {
    todo!("trim, parse as u16, and keep only ports greater than 0")
}
