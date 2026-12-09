//! # Lesson 46: To-Do App (Part 5 Project)
//!
//! Part 5: Building Programs (Project). First published 2026-12-09.
//!
//! Bring every Part 5 skill together into a clean, multi-module command-line
//! application: `clap` subcommands (`cli.rs`), typed domain errors with
//! `thiserror` (`model.rs`), buffered JSON persistence with `serde`/`serde_json`
//! and `anyhow` context chains (`storage.rs`), and end-to-end integration tests
//! in `tests/cli_workflow.rs`.
//!
//! Run it with: `cargo run -p l46-todo-app -- --file lessons/46-todo-app/samples/tasks.json list`

// --- LESSON START ---

pub mod cli;
pub mod model;
pub mod storage;

use std::io::Write;

use anyhow::Result;

pub use cli::{Cli, Command};
pub use model::{Priority, Task, TodoError, TodoStore};
pub use storage::{load_store, save_store};

/// Executes a parsed [`Cli`] command against the JSON store at `cli.file`,
/// writing user-facing output to `out`.
///
/// Notice that read-only commands (`list`) and failing commands never modify
/// the file on disk.
///
/// # Errors
///
/// Returns an `anyhow::Error` carrying both domain errors ([`TodoError`]) and
/// contextual file/JSON I/O errors.
pub fn execute<W: Write>(cli: &Cli, out: &mut W) -> Result<()> {
    let mut store = load_store(&cli.file)?;

    match &cli.command {
        Command::Add { title, priority } => {
            let added = store.add(title, *priority)?.clone();
            save_store(&cli.file, &store)?;
            writeln!(out, "Added: {added}")?;
        }
        Command::List { pending } => {
            let items = store.list(*pending);
            if items.is_empty() {
                writeln!(out, "No tasks found.")?;
            } else {
                for task in items {
                    writeln!(out, "{task}")?;
                }
            }
        }
        Command::Done { id } => {
            let completed = store.complete(*id)?.clone();
            save_store(&cli.file, &store)?;
            writeln!(out, "Completed: {completed}")?;
        }
        Command::Remove { id } => {
            let removed = store.remove(*id)?;
            save_store(&cli.file, &store)?;
            writeln!(out, "Removed: {removed}")?;
        }
        Command::ClearDone => {
            let count = store.clear_done();
            save_store(&cli.file, &store)?;
            writeln!(out, "Cleared {count} completed task(s).")?;
        }
    }

    Ok(())
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. Splitting a CLI crate into `model`, `storage`, `cli`, `lib`, and a thin
//    `main` keeps business logic testable without spawning child processes.
// 2. `#[derive(Subcommand)]` gives each action (`add`, `list`, `done`,
//    `remove`, `clear-done`) its own typed arguments and `--help` screen.
// 3. Combining `thiserror` in `model.rs` with `anyhow::Context` in `storage.rs`
//    gives both matchable library errors and rich user-facing diagnostics.
// 4. Only write back to disk after a mutating command succeeds, and always
//    flush `BufWriter` explicitly so persistence errors never vanish.

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    use super::*;

    #[test]
    fn cli_subcommands_pass_clap_debug_assert() {
        Cli::command().debug_assert();
        let parsed =
            Cli::try_parse_from(["todo", "--file", "my.json", "add", "-p", "high", "Ship"])
                .expect("valid add command");
        assert_eq!(
            parsed.command,
            Command::Add {
                title: String::from("Ship"),
                priority: Priority::High,
            }
        );
    }

    #[test]
    fn store_monotonic_ids_and_domain_errors() {
        let mut store = TodoStore::default();
        assert_eq!(
            store.add("   ", Priority::Normal),
            Err(TodoError::EmptyTitle)
        );

        let t1 = store.add("First", Priority::Low).expect("add 1").id;
        let t2 = store.add("Second", Priority::High).expect("add 2").id;
        assert_eq!((t1, t2), (1, 2));

        assert!(store.complete(1).expect("complete 1").done);
        assert_eq!(store.complete(1), Err(TodoError::AlreadyDone(1)));
        assert_eq!(store.complete(99), Err(TodoError::NotFound(99)));

        store.remove(2).expect("remove 2");
        let t3 = store.add("Third", Priority::Normal).expect("add 3").id;
        assert_eq!(t3, 3, "IDs stay monotonic after removal");

        assert_eq!(store.clear_done(), 1);
        assert_eq!(store.tasks.len(), 1);
    }
}
