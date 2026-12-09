//! # Exercise 1: Parsing and Validating With `Result` and `?`
//!
//! Implement two functions that never panic on bad input:
//! - `parse_port(text: &str) -> Result<u16, String>`: trim `text` and parse it
//!   as a `u16`. Return `Err` if parsing fails or if the port is `0`.
//! - `parse_host_port(spec: &str) -> Result<(String, u16), String>`: split
//!   `spec` on `':'` (`split_once(':')`), reject a missing `':'` or empty
//!   trimmed host with `Err`, and parse the port by calling `parse_port(...)?`.

pub fn parse_port(text: &str) -> Result<u16, String> {
    let _ = text;
    todo!()
}

pub fn parse_host_port(spec: &str) -> Result<(String, u16), String> {
    let _ = spec;
    todo!()
}
