//! # Exercise 3: Sorted Prefix Search Over a Contact Map
//!
//! Implement `search_by_prefix(contacts: &HashMap<String, String>, prefix: &str) -> Vec<(String, String)>`:
//! - Return every `(name, phone)` pair in `contacts` whose lowercased name
//!   starts with `prefix.trim().to_ascii_lowercase()`.
//! - Sort the returned `Vec<(String, String)>` in ascending alphabetical order
//!   so output is deterministic.

use std::collections::HashMap;

pub fn search_by_prefix(contacts: &HashMap<String, String>, prefix: &str) -> Vec<(String, String)> {
    let _ = (contacts, prefix);
    todo!()
}
