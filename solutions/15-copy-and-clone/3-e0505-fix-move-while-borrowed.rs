//! # Exercise 3: Fix Moving a Value While It Is Borrowed (`E0505`)
//!
//! This starter fails to compile with error `E0505` because `view` borrows
//! `note`, and `consume_len(note)` tries to move `note` while `view` is still
//! used on the `format!` line. Run
//! `cargo check -p x15-3-e0505-fix-move-while-borrowed`, read the error, and
//! pass `note.clone()` to `consume_len` so `note` stays owned while `view`
//! borrows it.

fn consume_len(text: String) -> usize {
    text.len()
}

pub fn describe_and_consume(input: &str) -> String {
    let note = String::from(input);
    let view: &str = &note;
    // Cloning gives `consume_len` its own owned String while `note` (and `view`) stays alive.
    let len = consume_len(note.clone());
    format!("{view} ({len} bytes)")
}
