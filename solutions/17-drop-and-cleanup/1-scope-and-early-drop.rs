//! # Exercise 1: Scope Ownership and Early `drop`
//!
//! Implement two functions:
//! - `consume_and_measure(text: String) -> usize`: take ownership of `text`,
//!   compute its byte length, and let it drop when the function returns.
//! - `release_then_build(temp_label: &str, final_label: &str) -> String`:
//!   create an owned `String` from `temp_label`, save its byte length,
//!   release it early with `drop(...)`, and return
//!   `format!("{final_label} (replaced {temp_len} bytes)")`.

pub fn consume_and_measure(text: String) -> usize {
    // `text` is owned by this function and dropped automatically when it returns.
    text.len()
}

pub fn release_then_build(temp_label: &str, final_label: &str) -> String {
    let temp = String::from(temp_label);
    let temp_len = temp.len();
    // Release `temp`'s heap buffer before building the replacement String.
    drop(temp);
    format!("{final_label} (replaced {temp_len} bytes)")
}
