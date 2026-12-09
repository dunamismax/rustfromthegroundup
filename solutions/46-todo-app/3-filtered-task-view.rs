//! # Exercise 3: Filter and Prioritize Tasks
//!
//! Implement `prioritized_view(tasks: &[Task], only_pending: bool, min_priority: Priority) -> Vec<&Task>`:
//! - Keep tasks whose `priority >= min_priority` and (when `only_pending` is
//!   `true`) whose `done == false`.
//! - Sort the resulting references with highest `priority` first (`High`, then
//!   `Normal`, then `Low`), breaking ties by ascending `id`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
}

pub fn prioritized_view(tasks: &[Task], only_pending: bool, min_priority: Priority) -> Vec<&Task> {
    let mut matching: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.priority >= min_priority && (!only_pending || !t.done))
        .collect();

    // Compare `b.priority` against `a.priority` for descending order, then
    // `a.id` against `b.id` for ascending tie-breaking.
    matching.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
    matching
}
