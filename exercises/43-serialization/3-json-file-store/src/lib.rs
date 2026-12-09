//! # Exercise 3: Save and Load JSON Files with Missing-File Default
//!
//! Implement `save_notes(path: &Path, notes: &[Note]) -> anyhow::Result<()>`
//! and `load_notes_or_empty(path: &Path) -> anyhow::Result<Vec<Note>>`:
//! - `save_notes` writes pretty JSON via `BufWriter`, adds a trailing newline,
//!   and explicitly calls `flush()`.
//! - `load_notes_or_empty` returns `Ok(Vec::new())` if `path` does not exist
//!   (`io::ErrorKind::NotFound`), reads and parses JSON via `BufReader` if it
//!   exists, and returns an `Err` with context if the file exists but contains
//!   invalid JSON.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: u32,
    pub body: String,
}

pub fn save_notes(path: &Path, notes: &[Note]) -> anyhow::Result<()> {
    let _ = (path, notes);
    todo!()
}

pub fn load_notes_or_empty(path: &Path) -> anyhow::Result<Vec<Note>> {
    let _ = path;
    todo!()
}
