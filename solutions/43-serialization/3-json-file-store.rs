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

use std::fs::File;
use std::io::{BufReader, BufWriter, ErrorKind, Write};
use std::path::Path;

use anyhow::Context;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: u32,
    pub body: String,
}

pub fn save_notes(path: &Path, notes: &[Note]) -> anyhow::Result<()> {
    let file =
        File::create(path).with_context(|| format!("failed to create '{}'", path.display()))?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, notes)
        .with_context(|| format!("failed to serialize notes to '{}'", path.display()))?;
    writeln!(writer).with_context(|| format!("failed to write newline to '{}'", path.display()))?;
    writer
        .flush()
        .with_context(|| format!("failed to flush '{}'", path.display()))?;
    Ok(())
}

pub fn load_notes_or_empty(path: &Path) -> anyhow::Result<Vec<Note>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(err).with_context(|| format!("failed to open '{}'", path.display()));
        }
    };
    let reader = BufReader::new(file);
    serde_json::from_reader(reader)
        .with_context(|| format!("failed to parse JSON in '{}'", path.display()))
}
