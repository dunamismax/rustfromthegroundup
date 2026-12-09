//! Binary entry point (`src/main.rs`) for Lesson 28: Contact Book.
//!
//! Keeps `main` thin by delegating all logic to the library crate
//! `l28_contact_book`, and returns `Result<(), String>` so I/O failures exit
//! cleanly without panicking.

use std::io;

use l28_contact_book::run_session;

fn main() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    run_session(&mut reader, &mut writer)?;
    Ok(())
}

// KEY TAKEAWAYS:
// - Structs with private fields and `Result`-returning constructors enforce
//   valid domain data (`Contact`) everywhere in the program.
// - Modeling user actions as a `Command` enum lets `match` guarantee every
//   command is handled.
// - Storing contacts in a `HashMap<String, Contact>` keyed by normalized name
//   gives fast case-insensitive lookup while sorting keys produces clean output.
// - Separating `book`, `command`, `lib.rs`, and a thin `main.rs` makes every
//   layer easy to read and test without needing a live terminal.
