//! # Lesson 42: Files and I/O
//!
//! Part 5: Building Programs. First published 2026-12-09.
//!
//! Reading and writing files safely across Linux, macOS, and Windows requires
//! three habits: construct paths with `Path` and `PathBuf` (never hard-coded
//! slashes), wrap `File` handles in `BufReader` and `BufWriter` to avoid a
//! system call per byte, and check every `io::Result` -- including `flush()`.
//!
//! Run the built-in demo:     `cargo run -p l42-files-and-io`
//! Inspect an existing file:  `cargo run -p l42-files-and-io -- lessons/42-files-and-io/samples/notes.txt`

// --- LESSON START ---

use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};

// =========================================================================
// 1. `Path` and `PathBuf` (the file-system counterparts to `&str` / `String`)
// =========================================================================
//
// Just as `&str` is a borrowed string slice and `String` is an owned growable
// string, a PATH has two types in `std::path`:
// - `&Path`:   borrowed view of a filesystem path (accept `&Path` in functions).
// - `PathBuf`: owned, heap-allocated path you can build with `.join(...)`.
//
// Always use `.join(...)` instead of `format!("{dir}/{file}")` so Windows gets
// native separators and edge cases like trailing slashes are handled for you.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStats {
    pub total_lines: usize,
    pub non_empty_lines: usize,
    pub words: usize,
}

pub fn describe_path(path: &Path) -> (String, String, String) {
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("(none)")
        .to_string();
    let extension = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("(none)")
        .to_string();
    let csv_name = path
        .with_extension("csv")
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("(none)")
        .to_string();
    (file_name, extension, csv_name)
}

// =========================================================================
// 2. Writing with `File::create` + `BufWriter` + explicit `flush()`
// =========================================================================
//
// Calling `write!` directly on a `File` triggers an OS system call on every
// tiny write. BUFFERED I/O collects small writes in an in-memory buffer and
// sends larger chunks to the OS at once.
//
// `File` closes automatically when dropped (RAII, Lesson 17), and `BufWriter`
// attempts to flush on drop -- BUT `Drop::drop` cannot return a `Result`, so
// any disk-full or permission error during drop would be silently ignored!
// Always call `writer.flush()?` explicitly before the `BufWriter` goes out of
// scope so every write error is checked.

pub fn write_lines_buffered(path: &Path, lines: &[&str]) -> Result<usize> {
    let file =
        File::create(path).with_context(|| format!("failed to create '{}'", path.display()))?;
    let mut writer = BufWriter::new(file);

    for line in lines {
        writeln!(writer, "{line}")
            .with_context(|| format!("failed to write to '{}'", path.display()))?;
    }

    // Explicit FLUSH: forces buffered bytes out to the OS and surfaces errors.
    writer
        .flush()
        .with_context(|| format!("failed to flush '{}'", path.display()))?;

    Ok(lines.len())
}

// =========================================================================
// 3. Reading line by line with `File::open` + `BufReader`
// =========================================================================
//
// For huge files, `fs::read_to_string` loads the entire file into RAM at once.
// `BufReader::new(file)` paired with a reused `String` buffer and `read_line`
// streams arbitrarily large files in constant memory and handles both Unix
// `\n` and Windows `\r\n` line endings cleanly via `.trim()`.

pub fn stats_from_reader<R: BufRead>(mut reader: R) -> io::Result<FileStats> {
    let mut line = String::new();
    let mut stats = FileStats {
        total_lines: 0,
        non_empty_lines: 0,
        words: 0,
    };

    loop {
        line.clear();
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            break; // EOF
        }
        stats.total_lines += 1;
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            stats.non_empty_lines += 1;
            stats.words += trimmed.split_whitespace().count();
        }
    }

    Ok(stats)
}

pub fn analyze_file(path: &Path) -> Result<FileStats> {
    let file = File::open(path).with_context(|| format!("failed to open '{}'", path.display()))?;
    let reader = BufReader::new(file);
    stats_from_reader(reader).with_context(|| format!("failed to read '{}'", path.display()))
}

// Small RAII helper so the self-contained demo and tests always clean up
// their temporary directory on every exit path, even on error.
struct TempWorkDir {
    path: PathBuf,
}

impl TempWorkDir {
    fn create(prefix: &str) -> Result<Self> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = env::temp_dir().join(format!("{prefix}-{pid}-{id}"));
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
    let user_args: Vec<String> = env::args().skip(1).collect();

    if let Some(arg_path) = user_args.first() {
        let path = Path::new(arg_path);
        let (name, ext, csv) = describe_path(path);
        println!("file_name: {name}");
        println!("extension: {ext}");
        println!("with_extension: {csv}");

        let stats = analyze_file(path)?;
        println!(
            "total lines: {}, non-empty: {}, words: {}",
            stats.total_lines, stats.non_empty_lines, stats.words
        );
        return Ok(());
    }

    let work = TempWorkDir::create("rftgu-l42")?;
    let report_path = work.path().join("report.txt");

    println!("=== 1. Path and PathBuf ===");
    let (name, ext, csv) = describe_path(&report_path);
    println!("file_name: {name}");
    println!("extension: {ext}");
    println!("with_extension: {csv}");

    println!();
    println!("=== 2. Writing with BufWriter + flush() ===");
    let sample_lines = [
        "Rust opens files with File::open and File::create.",
        "",
        "BufWriter batches writes.",
        "Always call flush.",
    ];
    let written = write_lines_buffered(&report_path, &sample_lines)?;
    println!("wrote {written} lines");

    println!();
    println!("=== 3. Reading line by line with BufReader ===");
    let stats = analyze_file(&report_path)?;
    println!(
        "total lines: {}, non-empty: {}, words: {}",
        stats.total_lines, stats.non_empty_lines, stats.words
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
// 1. Use `&Path` for borrowed file paths and `PathBuf` for owned paths built
//    with `.join(...)` so code works identically on Linux, macOS, and Windows.
// 2. `File` uses RAII to close the OS file handle automatically when dropped.
// 3. Wrap `File` in `BufReader` and `BufWriter` for BUFFERED I/O to avoid
//    paying a system call per tiny read or write.
// 4. Always call `.flush()?` on a `BufWriter` before it drops so write errors
//    are never silently swallowed.
// 5. Reusing a single `String` buffer with `BufRead::read_line` streams files
//    line by line in constant memory and handles both `\n` and `\r\n`.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describe_path_extracts_components_portably() {
        let p = PathBuf::from("logs").join("daily").join("report.txt");
        let (name, ext, csv) = describe_path(&p);
        assert_eq!(name, "report.txt");
        assert_eq!(ext, "txt");
        assert_eq!(csv, "report.csv");
    }

    #[test]
    fn write_and_analyze_real_file_with_crlf_and_blank_lines() -> Result<()> {
        let dir = TempWorkDir::create("rftgu-l42-test")?;
        let file_path = dir.path().join("crlf.txt");

        // Write Windows CRLF endings directly to prove cross-OS line handling.
        fs::write(&file_path, "first line\r\n\r\nsecond line here\r\n")?;
        let stats = analyze_file(&file_path)?;
        assert_eq!(
            stats,
            FileStats {
                total_lines: 3,
                non_empty_lines: 2,
                words: 5,
            }
        );

        let out_path = dir.path().join("written.txt");
        let count = write_lines_buffered(&out_path, &["one two", "", "three"])?;
        assert_eq!(count, 3);
        let written_stats = analyze_file(&out_path)?;
        assert_eq!(
            written_stats,
            FileStats {
                total_lines: 3,
                non_empty_lines: 2,
                words: 3,
            }
        );
        Ok(())
    }

    #[test]
    fn missing_file_returns_contextual_error_without_panicking() {
        let dir = TempWorkDir::create("rftgu-l42-missing").expect("temp dir");
        let missing = dir.path().join("never-created.txt");
        let err = analyze_file(&missing).expect_err("missing file must fail");
        let msg = format!("{err:#}");
        assert!(msg.contains("failed to open"));
        assert!(msg.contains("never-created.txt"));
    }

    #[test]
    fn stats_from_reader_handles_empty_stream() -> io::Result<()> {
        let stats = stats_from_reader(&b""[..])?;
        assert_eq!(
            stats,
            FileStats {
                total_lines: 0,
                non_empty_lines: 0,
                words: 0,
            }
        );
        Ok(())
    }
}
