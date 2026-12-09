//! # Exercise 1: Building `Send + Sync` Concurrent Helpers
//!
//! Implement `ThreadSafeCounter` and `SharedLog` so both are `Send + Sync`:
//! - `ThreadSafeCounter`: wraps an `AtomicUsize`, with `new(start: usize)`,
//!   `increment(&self) -> usize` (returns the new value after adding 1), and
//!   `value(&self) -> usize`.
//! - `SharedLog`: wraps an `Arc<Mutex<Vec<String>>>` and derives `Clone`, with
//!   `new()`, `push(&self, entry: String)`, and `snapshot(&self) -> Vec<String>`.

use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

pub struct ThreadSafeCounter {
    inner: AtomicUsize,
}

impl ThreadSafeCounter {
    #[must_use]
    pub fn new(start: usize) -> Self {
        let _ = start;
        todo!()
    }

    pub fn increment(&self) -> usize {
        let _ = &self.inner;
        todo!()
    }

    #[must_use]
    pub fn value(&self) -> usize {
        let _ = &self.inner;
        todo!()
    }
}

#[derive(Clone)]
pub struct SharedLog {
    entries: Arc<Mutex<Vec<String>>>,
}

impl Default for SharedLog {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedLog {
    #[must_use]
    pub fn new() -> Self {
        todo!()
    }

    pub fn push(&self, entry: String) {
        let _ = (&self.entries, entry);
        todo!()
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<String> {
        let _ = &self.entries;
        todo!()
    }
}
