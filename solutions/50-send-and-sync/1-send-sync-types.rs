//! # Exercise 1: Building `Send + Sync` Concurrent Helpers
//!
//! Implement `ThreadSafeCounter` and `SharedLog` so both are `Send + Sync`:
//! - `ThreadSafeCounter`: wraps an `AtomicUsize`, with `new(start: usize)`,
//!   `increment(&self) -> usize` (returns the new value after adding 1), and
//!   `value(&self) -> usize`.
//! - `SharedLog`: wraps an `Arc<Mutex<Vec<String>>>` and derives `Clone`, with
//!   `new()`, `push(&self, entry: String)`, and `snapshot(&self) -> Vec<String>`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub struct ThreadSafeCounter {
    inner: AtomicUsize,
}

impl ThreadSafeCounter {
    #[must_use]
    pub fn new(start: usize) -> Self {
        Self {
            inner: AtomicUsize::new(start),
        }
    }

    pub fn increment(&self) -> usize {
        // `fetch_add` returns the previous value, so add 1 to return the new value.
        self.inner.fetch_add(1, Ordering::Relaxed) + 1
    }

    #[must_use]
    pub fn value(&self) -> usize {
        self.inner.load(Ordering::SeqCst)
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
        Self {
            entries: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn push(&self, entry: String) {
        self.entries
            .lock()
            .expect("log mutex should not be poisoned")
            .push(entry);
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<String> {
        self.entries
            .lock()
            .expect("log mutex should not be poisoned")
            .clone()
    }
}
