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

use std::path::{Path, PathBuf};

pub fn backup_path(original: &Path) -> Option<PathBuf> {
    let _ = original;
    todo!()
}

pub fn has_extension_ci(path: &Path, expected: &str) -> bool {
    let _ = (path, expected);
    todo!()
}
