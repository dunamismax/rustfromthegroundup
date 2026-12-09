//! Buffered JSON persistence for [`TodoStore`].

use std::fs::{self, File};
use std::io::{BufReader, BufWriter, ErrorKind, Write};
use std::path::Path;

use anyhow::{Context, Result};

use crate::model::TodoStore;

/// Loads a [`TodoStore`] from `path`, returning an empty default store if the
/// file does not exist yet.
///
/// # Errors
///
/// Returns a contextual error if the file exists but cannot be opened or
/// contains malformed JSON.
pub fn load_store(path: &Path) -> Result<TodoStore> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(TodoStore::default()),
        Err(err) => {
            return Err(err).with_context(|| format!("failed to open '{}'", path.display()));
        }
    };

    let reader = BufReader::new(file);
    let store: TodoStore = serde_json::from_reader(reader)
        .with_context(|| format!("failed to parse tasks JSON in '{}'", path.display()))?;
    Ok(store)
}

/// Saves `store` to `path` as pretty-printed JSON, creating parent directories
/// when needed and flushing explicitly.
///
/// # Errors
///
/// Returns a contextual error if directory creation, serialization, writing,
/// or flushing fails.
pub fn save_store(path: &Path, store: &TodoStore) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory '{}'", parent.display()))?;
    }

    let file =
        File::create(path).with_context(|| format!("failed to create '{}'", path.display()))?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, store)
        .with_context(|| format!("failed to serialize tasks to '{}'", path.display()))?;
    writeln!(writer).with_context(|| format!("failed to write newline to '{}'", path.display()))?;
    writer
        .flush()
        .with_context(|| format!("failed to flush '{}'", path.display()))?;
    Ok(())
}
