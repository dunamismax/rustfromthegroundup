//! # Lesson 43: Serialization
//!
//! Part 5: Building Programs. First published 2026-12-09.
//!
//! Turning in-memory Rust structs and enums into bytes or text for storage and
//! back again is called serialization and deserialization. In this lesson you
//! will add `serde` (`features = ["derive"]`) and `serde_json` to save and load
//! the contact book from Lesson 28 as readable JSON, handle optional and
//! default fields cleanly for backward compatibility, and report malformed JSON
//! without panicking.
//!
//! Run the built-in demo:     `cargo run -p l43-serialization`
//! Load a saved contact book: `cargo run -p l43-serialization -- lessons/43-serialization/samples/contacts.json`

// --- LESSON START ---

use std::env;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

// =========================================================================
// 1. `serde` (`Serialize` and `Deserialize`) + `serde_json`
// =========================================================================
//
// `serde` (https://docs.rs/serde) is Rust's data-format-agnostic SERIALIZATION
// and DESERIALIZATION framework. You derive `Serialize` and `Deserialize` on
// your types once, and pair them with any format crate -- here `serde_json`
// (https://docs.rs/serde_json) for JSON.
//
// In `Cargo.toml`, we enable `serde`'s `derive` feature flag:
//   serde = { version = "=1.0.230", features = ["derive"] }
//   serde_json = "=1.0.157"
//
// Why `serde` instead of hand-writing JSON? Escaping quotes, Unicode escapes,
// nested structures, and clear line/column error messages are surprisingly
// tricky to get right by hand. `serde` generates fast, zero-reflection code at
// compile time.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub name: String,
    pub phone: String,
    pub email: String,

    // `#[serde(default)]` fills in `bool::default()` (`false`) if an older JSON
    // file omits the `"favorite"` field instead of failing deserialization.
    #[serde(default)]
    pub favorite: bool,

    // Combining `default` with `skip_serializing_if` keeps saved JSON tidy
    // when `notes` is `None`, while still reading files that omit `"notes"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

// Storing contacts in a `Vec<Contact>` (instead of a `HashMap`) guarantees
// deterministic field and element order when saving JSON to disk, so diffs stay
// clean and readable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactBook {
    pub version: u32,
    pub contacts: Vec<Contact>,
}

impl ContactBook {
    #[must_use]
    pub fn new(contacts: Vec<Contact>) -> Self {
        Self {
            version: 1,
            contacts,
        }
    }
}

// =========================================================================
// 2. Saving and loading JSON files with `BufWriter` / `BufReader`
// =========================================================================

pub fn save_contact_book(path: &Path, book: &ContactBook) -> Result<()> {
    let file =
        File::create(path).with_context(|| format!("failed to create '{}'", path.display()))?;
    let mut writer = BufWriter::new(file);

    serde_json::to_writer_pretty(&mut writer, book)
        .with_context(|| format!("failed to serialize contacts to '{}'", path.display()))?;
    // Trailing newline keeps the JSON file friendly to terminals and Git.
    writeln!(writer).with_context(|| format!("failed to write newline to '{}'", path.display()))?;
    writer
        .flush()
        .with_context(|| format!("failed to flush '{}'", path.display()))?;
    Ok(())
}

pub fn load_contact_book(path: &Path) -> Result<ContactBook> {
    let file = File::open(path).with_context(|| format!("failed to open '{}'", path.display()))?;
    let reader = BufReader::new(file);
    let book: ContactBook = serde_json::from_reader(reader)
        .with_context(|| format!("failed to parse JSON in '{}'", path.display()))?;
    Ok(book)
}

struct TempWorkDir {
    path: PathBuf,
}

impl TempWorkDir {
    fn create(prefix: &str) -> Result<Self> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("{prefix}-{}-{id}", std::process::id()));
        fs::create_dir_all(&path)
            .with_context(|| format!("failed to create temp dir '{}'", path.display()))?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempWorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run() -> Result<()> {
    if let Some(arg) = env::args().nth(1) {
        let book = load_contact_book(Path::new(&arg))?;
        println!(
            "Loaded {} contact(s) (format v{}):",
            book.contacts.len(),
            book.version
        );
        for c in &book.contacts {
            println!("- {} <{}> ({})", c.name, c.email, c.phone);
        }
        return Ok(());
    }

    let book = ContactBook::new(vec![
        Contact {
            name: String::from("Ada Lovelace"),
            phone: String::from("555-0101"),
            email: String::from("ada@analytical.org"),
            favorite: true,
            notes: Some(String::from("First programmer")),
        },
        Contact {
            name: String::from("Grace Hopper"),
            phone: String::from("555-0102"),
            email: String::from("grace@compiler.org"),
            favorite: false,
            notes: None,
        },
    ]);

    println!("=== 1. Serializing ContactBook to pretty JSON ===");
    let json = serde_json::to_string_pretty(&book).context("failed to format contact book JSON")?;
    println!("{json}");

    println!();
    println!("=== 2. Saving and reloading from disk ===");
    let dir = TempWorkDir::create("rftgu-l43")?;
    let file_path = dir.path().join("contacts.json");
    save_contact_book(&file_path, &book)?;
    let reloaded = load_contact_book(&file_path)?;
    println!(
        "round-trip matched: {} ({} contacts)",
        reloaded == book,
        reloaded.contacts.len()
    );

    println!();
    println!("=== 3. Backward-compatible defaults on older JSON ===");
    let legacy_json = r#"{"name":"Alan Turing","phone":"555-0103","email":"alan@bletchley.org"}"#;
    let legacy: Contact =
        serde_json::from_str(legacy_json).context("failed to parse legacy contact JSON")?;
    println!(
        "legacy contact: {} (favorite={}, notes={:?})",
        legacy.name, legacy.favorite, legacy.notes
    );

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. SERIALIZATION turns Rust structs/enums into a transport or storage format
//    like JSON; DESERIALIZATION parses that format back into typed Rust values.
// 2. `#[derive(Serialize, Deserialize)]` from `serde` works with `serde_json`
//    (and other formats) via compile-time code generation.
// 3. `#[serde(default)]` and `#[serde(skip_serializing_if = "Option::is_none")]`
//    keep JSON files clean and backward-compatible when new fields are added.
// 4. `serde_json::to_writer_pretty` and `serde_json::from_reader` stream
//    directly through `BufWriter` and `BufReader` (always call `.flush()?`).
// 5. Malformed JSON returns a structured `serde_json::Error` with line and
//    column numbers rather than panicking.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_book_round_trips_through_disk() -> Result<()> {
        let dir = TempWorkDir::create("rftgu-l43-rt")?;
        let path = dir.path().join("book.json");
        let original = ContactBook::new(vec![Contact {
            name: String::from("Katherine Johnson"),
            phone: String::from("555-0199"),
            email: String::from("katherine@nasa.gov"),
            favorite: true,
            notes: None,
        }]);

        save_contact_book(&path, &original)?;
        let raw = fs::read_to_string(&path)?;
        assert!(
            !raw.contains("\"notes\""),
            "None notes field should be omitted by skip_serializing_if"
        );

        let loaded = load_contact_book(&path)?;
        assert_eq!(loaded, original);
        Ok(())
    }

    #[test]
    fn defaults_fill_in_missing_optional_fields() -> Result<()> {
        let raw = r#"{"name":"Ada","phone":"555","email":"ada@example.com"}"#;
        let contact: Contact = serde_json::from_str(raw)?;
        assert!(!contact.favorite);
        assert_eq!(contact.notes, None);
        Ok(())
    }

    #[test]
    fn malformed_json_returns_descriptive_error_without_panicking() -> Result<()> {
        let dir = TempWorkDir::create("rftgu-l43-bad")?;
        let bad_path = dir.path().join("broken.json");
        fs::write(&bad_path, "{ not valid json }")?;

        let err = load_contact_book(&bad_path).expect_err("broken JSON must fail");
        let msg = format!("{err:#}");
        assert!(msg.contains("broken.json"));
        assert!(msg.contains("line 1"));
        Ok(())
    }
}
