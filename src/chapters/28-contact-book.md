# Lesson 28: Contact Book (Part 3 Project)

> **What you'll learn:** combining structs, methods, enums, `Option`, `Result` and `?`, `Vec`, `HashMap`, pattern matching, and multi-file modules to build a complete interactive contact book.
>
> **Before you start:** [Lesson 19: Structs](19-structs.md) through [Lesson 27: Modules and Visibility](27-modules-and-visibility.md).

This project closes Part 3 by putting every data-modeling tool you learned into
a single interactive program: a command-line **Contact Book** supporting `add`,
`find`, `edit`, `delete`, `list`, `help`, and `quit`. (In Lesson 43 you will
return to this contact book and save it to JSON files on disk.)

## Package Architecture

Just like Lesson 27, the package splits clean domain logic into a library crate
with focused submodules and keeps `src/main.rs` thin:

```text
lessons/28-contact-book/
|-- Cargo.toml
\-- src/
    |-- lib.rs         pub mod book, pub mod command, execute_command, run_session
    |-- book.rs        Contact & ContactBook (HashMap storage, validation, sorted listing)
    |-- command.rs     Command enum & parse_command (Result-based parser)
    \-- main.rs        locks stdin/stdout and delegates to run_session
```

Notice how each Part 3 concept carries a real job:

- **Structs with private fields (`Contact`, `ContactBook`):** `Contact::new`
  enforces non-empty names/phones and an `@` in email addresses, so invalid
  contacts can never enter the map.
- **`HashMap<String, Contact>` + `Vec<&Contact>`:** storing contacts under
  lowercased keys gives fast case-insensitive lookup while preserving each
  contact's original capitalization; `list_sorted()` sorts the keys into a
  `Vec` so listings are deterministic.
- **`Command` enum + exhaustive `match`:** parsing user input into a typed
  `Command` guarantees `execute_command` handles every action cleanly.
- **`Option` and `Result` + `?`:** missing contacts return `None` or `Err`,
  malformed lines print a clear `Error:` message and keep the session running,
  and EOF exits gracefully with `Goodbye!` -- never panicking on bad input.

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/28-contact-book/src/lib.rs}}
```

### `src/book.rs`

```rust,noplayground
{{#include ../../lessons/28-contact-book/src/book.rs}}
```

### `src/command.rs`

```rust,noplayground
{{#include ../../lessons/28-contact-book/src/command.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/28-contact-book/src/main.rs}}
```

## Run It

```sh
cargo run -p l28-contact-book
```

Try an interactive session (type each line and press Enter):

```text
add Ada Lovelace | 555-0101 | ada@example.com
add Grace Hopper | 555-0102 | grace@example.com
find ada lovelace
edit Ada Lovelace | 555-0199 | ada@analytical.org
list
delete Grace Hopper
list
quit
```

You should see:

```text
Contact Book (type 'help' for commands, 'quit' to exit)
Added: Ada Lovelace
Added: Grace Hopper
Found: Ada Lovelace | 555-0101 | ada@example.com
Updated: Ada Lovelace
Contacts (2):
  - Ada Lovelace | 555-0199 | ada@analytical.org
  - Grace Hopper | 555-0102 | grace@example.com
Deleted: Grace Hopper
Contacts (1):
  - Ada Lovelace | 555-0199 | ada@analytical.org
Goodbye!
```

Run all library and submodule tests with:

```sh
cargo test -p l28-contact-book
```

## Check Yourself

<!-- course:quiz 28-contact-book -->

## Try It Yourself

### Exercise 1: Build a Case-Insensitive `PhoneBook`

Complete `impl PhoneBook` below using `HashMap<String, String>` keyed by
`name.trim().to_ascii_lowercase()`:
- `PhoneBook::empty() -> Self`: create an empty `PhoneBook`.
- `add(&mut self, name: &str, phone: &str) -> Result<(), String>`: reject
  empty trimmed `name`/`phone` or an already-existing name with `Err`,
  otherwise insert and return `Ok(())`.
- `find(&self, name: &str) -> Option<&str>`: look up by lowercased trimmed
  name.
- `delete(&mut self, name: &str) -> Result<String, String>`: remove and
  return the stored phone number, or return `Err` if not found.

<!-- course:exercise 28-contact-book/1-contact-book-crud -->

### Exercise 2: Parse Contact Commands Into an Enum

Implement `parse_book_command(line: &str) -> Result<BookCommand, String>`:
- `"add <name> | <phone>"` -> `Ok(BookCommand::Add { name, phone })`
  (trimmed; return `Err` if `|` is missing or either side is empty).
- `"find <name>"` -> `Ok(BookCommand::Find(name))` (return `Err` if name is
  empty).
- `"quit"` -> `Ok(BookCommand::Quit)`.
- Match command verbs case-insensitively (`ADD`, `Find`, `QUIT`), and
  return `Err` for any unknown or empty line.

<!-- course:exercise 28-contact-book/2-command-parser -->

### Exercise 3: Sorted Prefix Search Over a Contact Map

Implement `search_by_prefix(contacts: &HashMap<String, String>, prefix: &str) -> Vec<(String, String)>`:
- Return every `(name, phone)` pair in `contacts` whose lowercased name
  starts with `prefix.trim().to_ascii_lowercase()`.
- Sort the returned `Vec<(String, String)>` in ascending alphabetical order
  so output is deterministic.

<!-- course:exercise 28-contact-book/3-sorted-prefix-search -->
