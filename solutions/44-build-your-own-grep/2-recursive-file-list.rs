//! # Exercise 2: Deterministic Recursive File Collection
//!
//! Implement `collect_files(root: &Path, recursive: bool) -> io::Result<Vec<PathBuf>>`:
//! - If `root` is a regular file, return `Ok(vec![root.to_path_buf()])`.
//! - If `root` is a directory and `recursive` is `false`, return
//!   `Err(io::Error::other("...is a directory..."))`.
//! - If `root` is a directory and `recursive` is `true`, walk all nested
//!   subdirectories and return every regular file path sorted lexicographically.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn collect_files(root: &Path, recursive: bool) -> io::Result<Vec<PathBuf>> {
    let meta = fs::metadata(root)?;
    if meta.is_file() {
        return Ok(vec![root.to_path_buf()]);
    }
    if meta.is_dir() {
        if !recursive {
            return Err(io::Error::other(format!(
                "'{}' is a directory",
                root.display()
            )));
        }
        let mut files = Vec::new();
        walk(root, &mut files)?;
        files.sort();
        return Ok(files);
    }
    Ok(Vec::new())
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let meta = fs::metadata(&path)?;
        if meta.is_dir() {
            walk(&path, out)?;
        } else if meta.is_file() {
            out.push(path);
        }
    }
    Ok(())
}
