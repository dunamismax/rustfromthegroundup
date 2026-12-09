//! # Exercise 2: Thread-Safe Chat Room Roster
//!
//! Implement `Roster` (backed by `Mutex<BTreeMap<u64, String>>`):
//! - `join(&self, id: u64) -> String` inserts `"guest-{id}"` and returns it.
//! - `rename(&self, id: u64, new_name: &str) -> Result<String, String>` rejects
//!   missing `id`, rejects case-insensitive duplicates held by another `id`,
//!   updates the stored name, and returns the previous name.
//! - `leave(&self, id: u64) -> Option<String>` removes `id` and returns its
//!   last nickname.
//! - `online(&self) -> Vec<String>` returns all current nicknames sorted
//!   alphabetically.

use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct Roster {
    users: Mutex<BTreeMap<u64, String>>,
}

impl Roster {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn join(&self, id: u64) -> String {
        let _ = (&self.users, id);
        todo!()
    }

    pub fn rename(&self, id: u64, new_name: &str) -> Result<String, String> {
        let _ = (&self.users, id, new_name);
        todo!()
    }

    pub fn leave(&self, id: u64) -> Option<String> {
        let _ = (&self.users, id);
        todo!()
    }

    #[must_use]
    pub fn online(&self) -> Vec<String> {
        let _ = &self.users;
        todo!()
    }
}
