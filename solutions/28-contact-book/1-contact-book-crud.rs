//! # Exercise 1: Build a Case-Insensitive `PhoneBook`
//!
//! Complete `impl PhoneBook` below using `HashMap<String, String>` keyed by
//! `name.trim().to_ascii_lowercase()`:
//! - `PhoneBook::empty() -> Self`: create an empty `PhoneBook`.
//! - `add(&mut self, name: &str, phone: &str) -> Result<(), String>`: reject
//!   empty trimmed `name`/`phone` or an already-existing name with `Err`,
//!   otherwise insert and return `Ok(())`.
//! - `find(&self, name: &str) -> Option<&str>`: look up by lowercased trimmed
//!   name.
//! - `delete(&mut self, name: &str) -> Result<String, String>`: remove and
//!   return the stored phone number, or return `Err` if not found.

use std::collections::HashMap;

#[derive(Debug)]
pub struct PhoneBook {
    entries: HashMap<String, String>,
}

impl PhoneBook {
    pub fn empty() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    pub fn add(&mut self, name: &str, phone: &str) -> Result<(), String> {
        let key = name.trim().to_ascii_lowercase();
        let phone = phone.trim();
        if key.is_empty() {
            return Err(String::from("name cannot be empty"));
        }
        if phone.is_empty() {
            return Err(String::from("phone cannot be empty"));
        }
        if self.entries.contains_key(&key) {
            return Err(format!("'{name}' already exists"));
        }
        self.entries.insert(key, String::from(phone));
        Ok(())
    }

    pub fn find(&self, name: &str) -> Option<&str> {
        let key = name.trim().to_ascii_lowercase();
        self.entries.get(&key).map(String::as_str)
    }

    pub fn delete(&mut self, name: &str) -> Result<String, String> {
        let key = name.trim().to_ascii_lowercase();
        let Some(removed) = self.entries.remove(&key) else {
            return Err(format!("'{name}' not found"));
        };
        Ok(removed)
    }
}
