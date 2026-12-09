//! # Exercise 2: Dispatch `clap` Subcommands
//!
//! Implement `summarize_command(cli: &TaskCli) -> String`:
//! - For `TaskAction::Add { title }`, return `"add:{title}"`.
//! - For `TaskAction::Done { id }`, return `"done:{id}"`.
//! - For `TaskAction::List { all }`, return `"list:all"` when `all` is `true`
//!   and `"list:pending"` when `all` is `false`.

use clap::{Parser, Subcommand};

#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct TaskCli {
    #[command(subcommand)]
    pub action: TaskAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum TaskAction {
    /// Add a task.
    Add { title: String },
    /// Complete a task by ID.
    Done { id: u64 },
    /// List tasks.
    List {
        #[arg(short, long)]
        all: bool,
    },
}

pub fn summarize_command(cli: &TaskCli) -> String {
    match &cli.action {
        TaskAction::Add { title } => format!("add:{title}"),
        TaskAction::Done { id } => format!("done:{id}"),
        TaskAction::List { all: true } => String::from("list:all"),
        TaskAction::List { all: false } => String::from("list:pending"),
    }
}
