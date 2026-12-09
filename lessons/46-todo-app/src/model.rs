//! Core domain types and business rules for the Part 5 to-do manager.

use std::fmt;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Low => write!(f, "low"),
            Self::Normal => write!(f, "normal"),
            Self::High => write!(f, "high"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub priority: Priority,
    #[serde(default)]
    pub done: bool,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = if self.done { 'x' } else { ' ' };
        write!(
            f,
            "[{mark}] #{} ({}) {}",
            self.id, self.priority, self.title
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TodoError {
    #[error("task title cannot be empty")]
    EmptyTitle,

    #[error("task #{0} not found")]
    NotFound(u64),

    #[error("task #{0} is already marked done")]
    AlreadyDone(u64),
}

/// Persistent collection of tasks with monotonically increasing IDs.
///
/// IDs are never reused after removal so scripts or notes referencing `#3`
/// never accidentally modify a different task later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoStore {
    pub next_id: u64,
    #[serde(default)]
    pub tasks: Vec<Task>,
}

impl Default for TodoStore {
    fn default() -> Self {
        Self {
            next_id: 1,
            tasks: Vec::new(),
        }
    }
}

impl TodoStore {
    /// Adds a new pending task and returns a reference to it.
    ///
    /// # Errors
    ///
    /// Returns [`TodoError::EmptyTitle`] if `title` trims to empty.
    pub fn add(&mut self, title: &str, priority: Priority) -> Result<&Task, TodoError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            title: trimmed.to_string(),
            priority,
            done: false,
        });
        Ok(self.tasks.last().expect("just pushed one task"))
    }

    /// Marks task `id` as completed and returns a reference to it.
    ///
    /// # Errors
    ///
    /// Returns [`TodoError::NotFound`] or [`TodoError::AlreadyDone`].
    pub fn complete(&mut self, id: u64) -> Result<&Task, TodoError> {
        let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) else {
            return Err(TodoError::NotFound(id));
        };
        if task.done {
            return Err(TodoError::AlreadyDone(id));
        }
        task.done = true;
        Ok(task)
    }

    /// Removes task `id` and returns the removed [`Task`].
    ///
    /// # Errors
    ///
    /// Returns [`TodoError::NotFound`] if no task has that ID.
    pub fn remove(&mut self, id: u64) -> Result<Task, TodoError> {
        let Some(pos) = self.tasks.iter().position(|t| t.id == id) else {
            return Err(TodoError::NotFound(id));
        };
        Ok(self.tasks.remove(pos))
    }

    /// Removes all completed tasks and returns how many were removed.
    pub fn clear_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        before - self.tasks.len()
    }

    /// Returns tasks filtered by pending status (if requested).
    #[must_use]
    pub fn list(&self, only_pending: bool) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|t| !only_pending || !t.done)
            .collect()
    }
}
