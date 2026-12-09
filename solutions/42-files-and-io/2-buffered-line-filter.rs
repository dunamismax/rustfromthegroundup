//! # Exercise 2: Filtered Buffered File Copy
//!
//! Implement `copy_non_empty_lines(src: &Path, dst: &Path) -> io::Result<usize>`:
//! - Open `src` with `File::open` and wrap it in `BufReader`.
//! - Create `dst` with `File::create` and wrap it in `BufWriter`.
//! - Read line by line; skip lines that are empty after `.trim()` (handling
//!   both `\n` and `\r\n`), and write each non-empty trimmed line followed by
//!   `\n` to `dst`.
//! - Explicitly `flush()` the `BufWriter` and return the count of lines written.

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

pub fn copy_non_empty_lines(src: &Path, dst: &Path) -> io::Result<usize> {
    let input = File::open(src)?;
    let output = File::create(dst)?;
    let mut reader = BufReader::new(input);
    let mut writer = BufWriter::new(output);

    let mut line = String::new();
    let mut written: usize = 0;

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            writeln!(writer, "{trimmed}")?;
            written += 1;
        }
    }

    // Flush explicitly so any final OS write error is returned via `?`.
    writer.flush()?;
    Ok(written)
}
