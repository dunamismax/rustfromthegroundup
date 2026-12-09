//! Binary entry point for Lesson 46: To-Do App (Part 5 Project).
//!
//! Run it with: `cargo run -p l46-todo-app -- --file lessons/46-todo-app/samples/tasks.json list`

use std::io;
use std::process::ExitCode;

use clap::Parser;
use l46_todo_app::{Cli, execute};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    match execute(&cli, &mut out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
