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
    let trimmed = line.trim();
    let (verb, rest) = match trimmed.split_once(char::is_whitespace) {
        Some((v, r)) => (v.to_ascii_lowercase(), r.trim()),
        None => (trimmed.to_ascii_lowercase(), ""),
    };

    match verb.as_str() {
        "add" => {
            let Some((raw_name, raw_phone)) = rest.split_once('|') else {
                return Err(String::from("expected 'add <name> | <phone>'"));
            };
            let name = raw_name.trim();
            let phone = raw_phone.trim();
            if name.is_empty() || phone.is_empty() {
                return Err(String::from("name and phone cannot be empty"));
            }
            Ok(BookCommand::Add {
                name: String::from(name),
                phone: String::from(phone),
            })
        }
        "find" => {
            if rest.is_empty() {
                return Err(String::from("find requires a name"));
            }
            Ok(BookCommand::Find(String::from(rest)))
        }
        "quit" => Ok(BookCommand::Quit),
        _ => Err(format!("unknown command '{trimmed}'")),
    }
}
