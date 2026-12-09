//! # Exercise 2: Match Variants With Data in a Command Router
//!
//! Using the `Command` enum below, implement `run_command(cmd: &Command) -> String`:
//! - `Command::Quit` returns `"bye"`.
//! - `Command::Echo(msg)` returns a clone of `msg`.
//! - `Command::Repeat { text, times }` returns `text` repeated `*times` times
//!   with no separator (e.g., `text = "ha"`, `times = 3` -> `"hahaha"`;
//!   `times = 0` -> `""`).

#[derive(Debug)]
pub enum Command {
    Quit,
    Echo(String),
    Repeat { text: String, times: usize },
}

pub fn run_command(cmd: &Command) -> String {
    match cmd {
        Command::Quit => String::from("bye"),
        Command::Echo(msg) => msg.clone(),
        Command::Repeat { text, times } => text.repeat(*times),
    }
}
