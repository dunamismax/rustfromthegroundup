//! # Exercise 1: Cross-Platform Path Helpers
//!
//! Implement two helpers using `std::path::{Path, PathBuf}`:
//! - `backup_path(original: &Path) -> Option<PathBuf>`: appends `".bak"` to the
//!   file name while preserving the parent directory (for example
//!   `logs/app.txt` becomes `logs/app.txt.bak`, and `README` becomes
//!   `README.bak`). Return `None` if `original.file_name()` is `None`.
//! - `has_extension_ci(path: &Path, expected: &str) -> bool`: returns `true` if
//!   `path` has a UTF-8 extension matching `expected` ASCII case-insensitively
//!   (without a leading dot, e.g. `"txt"` matches `"TXT"` and `"Txt"`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub fn backup_path(original: &Path) -> Option<PathBuf> {
    // Using `OsString` avoids losing non-UTF-8 characters in filenames and
    // appends `.bak` instead of replacing an existing extension.
    let mut name = OsString::from(original.file_name()?);
    name.push(".bak");
    Some(original.with_file_name(name))
}

pub fn has_extension_ci(path: &Path, expected: &str) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(expected))
}
