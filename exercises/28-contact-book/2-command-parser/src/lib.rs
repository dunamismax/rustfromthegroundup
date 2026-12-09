//! # Exercise 2: Parse Contact Commands Into an Enum
//!
//! Implement `parse_book_command(line: &str) -> Result<BookCommand, String>`:
//! - `"add <name> | <phone>"` -> `Ok(BookCommand::Add { name, phone })`
//!   (trimmed; return `Err` if `|` is missing or either side is empty).
//! - `"find <name>"` -> `Ok(BookCommand::Find(name))` (return `Err` if name is
//!   empty).
//! - `"quit"` -> `Ok(BookCommand::Quit)`.
//! - Match command verbs case-insensitively (`ADD`, `Find`, `QUIT`), and
//!   return `Err` for any unknown or empty line.

#[derive(Debug)]
pub enum BookCommand {
    Add { name: String, phone: String },
    Find(String),
    Quit,
}

pub fn parse_book_command(line: &str) -> Result<BookCommand, String> {
    let _ = line;
    todo!()
}
