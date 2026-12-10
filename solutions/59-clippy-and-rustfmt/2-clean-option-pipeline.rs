//! # Exercise 2: Clean Option Pipeline
//!
//! Implement `parse_positive_port` using `Option` combinators instead of
//! nested `match` blocks: trim `raw`, parse it as a `u16`, and return
//! `Some(port)` only when `port > 0` (otherwise `None`).

#[must_use]
pub fn parse_positive_port(raw: Option<&str>) -> Option<u16> {
    // `.and_then` chains fallible steps cleanly without nested `match`
    // boilerplate, and `.filter` enforces `port > 0`.
    raw.and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|&port| port > 0)
}
