//! # Exercise 2: Deterministic Recursive File Collection
//!
//! Implement `collect_files(root: &Path, recursive: bool) -> io::Result<Vec<PathBuf>>`:
//! - If `root` is a regular file, return `Ok(vec![root.to_path_buf()])`.
//! - If `root` is a directory and `recursive` is `false`, return
//!   `Err(io::Error::other("...is a directory..."))`.
//! - If `root` is a directory and `recursive` is `true`, walk all nested
//!   subdirectories and return every regular file path sorted lexicographically.

use std::io;
use std::path::{Path, PathBuf};

pub fn collect_files(root: &Path, recursive: bool) -> io::Result<Vec<PathBuf>> {
    let _ = (root, recursive);
    todo!()
}
