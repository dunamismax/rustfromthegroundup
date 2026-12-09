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
    // `split_once` separates at the first colon without allocating a Vec.
    let Some((raw_name, raw_qty)) = line.split_once(':') else {
        return Err(String::from("missing ':' separator"));
    };

    let name = raw_name.trim();
    if name.is_empty() {
        return Err(String::from("item name cannot be empty"));
    }

    let qty_text = raw_qty.trim();
    let qty: u32 = qty_text
        .parse()
        .map_err(|_| format!("invalid quantity '{qty_text}'"))?;

    if qty == 0 {
        return Err(String::from("quantity must be at least 1"));
    }

    Ok((name.to_string(), qty))
}
