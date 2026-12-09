//! # Exercise 2: Shared Mutable Log With `Rc<RefCell<Vec<String>>>`
//!
//! Complete `SharedLog` so multiple handles share and append to the same log:
//! - `SharedLog::empty() -> Self`: create an empty shared log.
//! - `share(&self) -> Self`: return another handle pointing to the same log
//!   using `Rc::clone`.
//! - `push(&self, entry: &str)`: append `String::from(entry)` using
//!   `borrow_mut()`.
//! - `snapshot(&self) -> Vec<String>`: return a cloned copy of all entries.
//! - `owner_count(&self) -> usize`: return `Rc::strong_count(&self.entries)`.

use std::cell::RefCell;
use std::rc::Rc;

pub struct SharedLog {
    entries: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    pub fn empty() -> Self {
        Self {
            entries: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn share(&self) -> Self {
        // `Rc::clone` bumps the reference count without copying the vector.
        Self {
            entries: Rc::clone(&self.entries),
        }
    }

    pub fn push(&self, entry: &str) {
        self.entries.borrow_mut().push(String::from(entry));
    }

    pub fn snapshot(&self) -> Vec<String> {
        self.entries.borrow().clone()
    }

    pub fn owner_count(&self) -> usize {
        Rc::strong_count(&self.entries)
    }
}
