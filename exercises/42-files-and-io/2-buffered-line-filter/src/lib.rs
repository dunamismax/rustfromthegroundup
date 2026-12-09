//! # Exercise 2: Filtered Buffered File Copy
//!
//! Implement `copy_non_empty_lines(src: &Path, dst: &Path) -> io::Result<usize>`:
//! - Open `src` with `File::open` and wrap it in `BufReader`.
//! - Create `dst` with `File::create` and wrap it in `BufWriter`.
//! - Read line by line; skip lines that are empty after `.trim()` (handling
//!   both `\n` and `\r\n`), and write each non-empty trimmed line followed by
//!   `\n` to `dst`.
//! - Explicitly `flush()` the `BufWriter` and return the count of lines written.

use std::io;
use std::path::Path;

pub fn copy_non_empty_lines(src: &Path, dst: &Path) -> io::Result<usize> {
    let _ = (src, dst);
    todo!()
}
