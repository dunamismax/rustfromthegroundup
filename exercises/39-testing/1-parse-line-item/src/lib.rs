//! # Exercise 1: Parse a Line Item
//!
//! Implement `parse_item(line: &str) -> Result<(String, u32), String>` for
//! strings in the format `"item:qty"`:
//! - Split on the first `':'`; return `Err("missing ':' separator".into())` if
//!   none exists.
//! - Trim whitespace around both the item name and quantity.
//! - Return `Err("item name cannot be empty".into())` if the trimmed name is
//!   empty.
//! - Parse the quantity as `u32`; return an error if it is not a valid `u32`
//!   or if the quantity is `0` (`"quantity must be at least 1"`).

pub fn parse_item(line: &str) -> Result<(String, u32), String> {
    let _ = line;
    todo!()
}
