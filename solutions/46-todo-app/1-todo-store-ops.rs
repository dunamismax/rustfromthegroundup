//! # Exercise 1: Monotonic To-Do Store Operations
//!
//! Implement `TodoList::add`, `TodoList::complete`, `TodoList::remove`, and
//! `TodoList::pending_count`:
//! - `add` trims `title`, rejects blank titles with `ListError::EmptyTitle`,
//!   assigns monotonically increasing IDs starting at `1` (never reusing IDs
//!   after removal), and returns the newly assigned ID.
//! - `complete` marks the task `done = true`, returning `ListError::NotFound`
//!   or `ListError::AlreadyDone` on error.
//! - `remove` deletes the task with `id` or returns `ListError::NotFound`.
//! - `pending_count` returns the number of tasks where `done == false`.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ListError {
    #[error("title cannot be empty")]
    EmptyTitle,
    #[error("item #{0} not found")]
    NotFound(u64),
    #[error("item #{0} is already done")]
    AlreadyDone(u64),
}

#[derive(Debug, Default)]
pub struct TodoList {
    next_id: u64,
    items: Vec<Item>,
}

impl TodoList {
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_id: 1,
            items: Vec::new(),
        }
    }

    pub fn add(&mut self, title: &str) -> Result<u64, ListError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(ListError::EmptyTitle);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Item {
            id,
            title: trimmed.to_string(),
            done: false,
        });
        Ok(id)
    }

    pub fn complete(&mut self, id: u64) -> Result<(), ListError> {
        let Some(item) = self.items.iter_mut().find(|i| i.id == id) else {
            return Err(ListError::NotFound(id));
        };
        if item.done {
            return Err(ListError::AlreadyDone(id));
        }
        item.done = true;
        Ok(())
    }

    pub fn remove(&mut self, id: u64) -> Result<Item, ListError> {
        let Some(idx) = self.items.iter().position(|i| i.id == id) else {
            return Err(ListError::NotFound(id));
        };
        Ok(self.items.remove(idx))
    }

    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.items.iter().filter(|i| !i.done).count()
    }
}
