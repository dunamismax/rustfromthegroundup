//! # Lesson 28: Contact Book (Part 3 Project)
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! An interactive command-line contact book (add, find, edit, delete, list)
//! bringing together every concept from Part 3: structs, methods, enums,
//! `Option`, `Result` and `?`, `Vec`, `HashMap`, pattern matching, and
//! multi-file modules.
//!
//! Run it with: `cargo run -p l28-contact-book`

// --- LESSON START ---

pub mod book;
pub mod command;

pub use book::{Contact, ContactBook};
pub use command::{Command, parse_command};

use std::io::{BufRead, Write};

const HELP_TEXT: &str = "\
Commands:
  add <name> | <phone> | <email>
  find <name>
  edit <name> | <phone> | <email>
  delete <name>
  list
  help
  quit";

// Executes one parsed command against `book`, returning the response text to
// print or an error message if the operation fails (never panicking).
pub fn execute_command(book: &mut ContactBook, cmd: Command) -> Result<String, String> {
    match cmd {
        Command::Add { name, phone, email } => {
            let contact = Contact::new(name, phone, email)?;
            let display_name = contact.name().to_string();
            book.add(contact)?;
            Ok(format!("Added: {display_name}"))
        }
        Command::Find(name) => match book.find(&name) {
            Some(contact) => Ok(format!("Found: {}", contact.format_line())),
            None => Ok(format!("Not found: {name}")),
        },
        Command::Edit { name, phone, email } => {
            let updated_name = book.edit(&name, phone, email)?;
            Ok(format!("Updated: {updated_name}"))
        }
        Command::Delete(name) => {
            let removed = book.delete(&name)?;
            Ok(format!("Deleted: {}", removed.name()))
        }
        Command::List => {
            let contacts = book.list_sorted();
            if contacts.is_empty() {
                return Ok(String::from("Contacts (0): (empty)"));
            }
            let mut out = format!("Contacts ({}):", contacts.len());
            for contact in contacts {
                out.push_str("\n  - ");
                out.push_str(&contact.format_line());
            }
            Ok(out)
        }
        Command::Help => Ok(String::from(HELP_TEXT)),
        Command::Quit => Ok(String::from("Goodbye!")),
    }
}

// Runs the interactive read-eval-print loop over any `BufRead` / `Write`,
// handling invalid commands, CRLF line endings, and EOF cleanly without panicking.
pub fn run_session(reader: &mut impl BufRead, writer: &mut impl Write) -> Result<(), String> {
    write_line(
        writer,
        "Contact Book (type 'help' for commands, 'quit' to exit)",
    )?;

    let mut book = ContactBook::empty();
    let mut line = String::new();

    loop {
        line.clear();
        let bytes = match reader.read_line(&mut line) {
            Ok(n) => n,
            Err(err) => return Err(format!("input error: {err}")),
        };
        if bytes == 0 {
            write_line(writer, "Goodbye!")?;
            return Ok(());
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let cmd = match parse_command(trimmed) {
            Ok(c) => c,
            Err(msg) => {
                write_line(writer, &format!("Error: {msg}"))?;
                continue;
            }
        };

        let is_quit = matches!(cmd, Command::Quit);
        match execute_command(&mut book, cmd) {
            Ok(reply) => write_line(writer, &reply)?,
            Err(msg) => write_line(writer, &format!("Error: {msg}"))?,
        }
        if is_quit {
            return Ok(());
        }
    }
}

fn write_line(writer: &mut impl Write, text: &str) -> Result<(), String> {
    if writeln!(writer, "{text}").is_err() {
        return Err(String::from("failed to write output"));
    }
    Ok(())
}

// --- LESSON END ---

// Automated tests (`cargo test -p l28-contact-book`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::run_session;

    #[test]
    fn full_crud_session_works_end_to_end() {
        let input = "\
add Ada Lovelace | 555-0101 | ada@example.com
find ada lovelace
edit Ada Lovelace | 555-0199 | ada@new.org
list
delete Ada Lovelace
list
quit
";
        let mut reader = input.as_bytes();
        let mut out = Vec::new();
        run_session(&mut reader, &mut out).expect("session must succeed");
        let text = String::from_utf8(out).expect("output is UTF-8");

        assert!(text.contains("Added: Ada Lovelace"));
        assert!(text.contains("Found: Ada Lovelace | 555-0101 | ada@example.com"));
        assert!(text.contains("Updated: Ada Lovelace"));
        assert!(text.contains("Contacts (1):"));
        assert!(text.contains("Deleted: Ada Lovelace"));
        assert!(text.contains("Contacts (0): (empty)"));
        assert!(text.contains("Goodbye!"));
    }

    #[test]
    fn handles_garbage_crlf_and_eof_without_panicking() {
        let input = "nonsense\r\nadd bad\r\ndelete Missing\r\n";
        let mut reader = input.as_bytes();
        let mut out = Vec::new();
        run_session(&mut reader, &mut out).expect("garbage + EOF must not fail or panic");
        let text = String::from_utf8(out).expect("output is UTF-8");

        assert!(text.contains("Error: unknown command"));
        assert!(text.contains("Error: add requires"));
        assert!(text.contains("Error: contact 'Missing' not found"));
        assert!(text.contains("Goodbye!"));
    }
}
