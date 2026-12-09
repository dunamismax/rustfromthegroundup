//! Declarative CLI with `clap` subcommands (`add`, `list`, `done`, `remove`, `clear-done`).

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::model::Priority;

/// A command-line to-do manager backed by a JSON file.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "todo", version, about)]
pub struct Cli {
    /// Path to the JSON file storing tasks.
    #[arg(short, long, default_value = "todos.json")]
    pub file: PathBuf,

    /// Action to perform.
    #[command(subcommand)]
    pub command: Command,
}

// A SUBCOMMAND turns one binary into a multi-action tool (`todo add ...`,
// `todo list --pending`, `todo done 1`), each with its own flags and `--help`.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Command {
    /// Add a new task to the list.
    Add {
        /// Short description of the task.
        title: String,

        /// Task priority (`low`, `normal`, or `high`).
        #[arg(short, long, value_enum, default_value_t = Priority::Normal)]
        priority: Priority,
    },

    /// List saved tasks.
    List {
        /// Show only tasks that are not yet done.
        #[arg(short, long)]
        pending: bool,
    },

    /// Mark a task as completed by ID.
    Done {
        /// Numeric ID of the task to complete.
        id: u64,
    },

    /// Delete a task permanently by ID.
    Remove {
        /// Numeric ID of the task to remove.
        id: u64,
    },

    /// Remove all completed tasks from the list.
    ClearDone,
}
