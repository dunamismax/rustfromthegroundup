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
        let nick = format!("guest-{id}");
        self.users
            .lock()
            .expect("roster mutex not poisoned")
            .insert(id, nick.clone());
        nick
    }

    pub fn rename(&self, id: u64, new_name: &str) -> Result<String, String> {
        let mut users = self.users.lock().expect("roster mutex not poisoned");
        if !users.contains_key(&id) {
            return Err(format!("unknown client id {id}"));
        }

        // Reject duplicates owned by any OTHER client id (case-insensitively).
        let taken = users
            .iter()
            .any(|(&other, existing)| other != id && existing.eq_ignore_ascii_case(new_name));
        if taken {
            return Err(format!("nickname '{new_name}' is already taken"));
        }

        let old = users
            .insert(id, new_name.to_string())
            .expect("key existence was verified above");
        Ok(old)
    }

    pub fn leave(&self, id: u64) -> Option<String> {
        self.users
            .lock()
            .expect("roster mutex not poisoned")
            .remove(&id)
    }

    #[must_use]
    pub fn online(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .users
            .lock()
            .expect("roster mutex not poisoned")
            .values()
            .cloned()
            .collect();
        names.sort();
        names
    }
}
