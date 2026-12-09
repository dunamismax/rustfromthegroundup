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
        todo!()
    }

    pub fn add(&mut self, name: &str, phone: &str) -> Result<(), String> {
        let _ = (&mut self.entries, name, phone);
        todo!()
    }

    pub fn find(&self, name: &str) -> Option<&str> {
        let _ = (&self.entries, name);
        todo!()
    }

    pub fn delete(&mut self, name: &str) -> Result<String, String> {
        let _ = (&mut self.entries, name);
        todo!()
    }
}
