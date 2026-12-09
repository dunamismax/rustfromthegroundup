//! # Lesson 50: `Send` and `Sync`
//!
//! Part 6: Fearless Concurrency. First published 2026-12-09.
//!
//! Understand the two marker traits behind Rust's fearless concurrency --
//! `Send` and `Sync` -- why the compiler derives them automatically for your
//! structs, which standard types intentionally opt out, and how they power a
//! parallel work-stealing file analyzer.
//!
//! Run it with: `cargo run -p l50-send-and-sync -- lessons/50-send-and-sync/samples/alpha.txt lessons/50-send-and-sync/samples/beta.txt lessons/50-send-and-sync/samples/gamma.txt`

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

// --- LESSON START ---

// How did the compiler know in Lesson 49 that `Arc<Mutex<usize>>` could cross
// into `thread::spawn`, while `Rc<i32>` could not?
//
// The answer is two MARKER TRAITS in `std::marker` (traits with no methods
// that encode safety promises for the compiler):
//
// 1. SEND: a type `T` is `Send` if transferring ownership of `T` to another
//    thread is safe. Almost every Rust type is `Send` (`i32`, `String`, `Vec`,
//    `Box`, `Mutex<T>`, `AtomicUsize`, and even `RefCell<T>`!). `Rc<T>` is
//    NOT `Send` because two threads dropping clones could race on its
//    non-atomic reference count.
//
// 2. SYNC: a type `T` is `Sync` if sharing `&T` across multiple threads at the
//    same time is safe. Formally: `T` is `Sync` if and only if `&T` is `Send`.
//    `RefCell<T>` is NOT `Sync` because its runtime borrow counter is
//    non-atomic; `Mutex<T>` IS `Sync` because it synchronizes access with a
//    lock!
//
// Both `Send` and `Sync` are AUTO TRAITS: the compiler automatically
// implements them for your structs and enums whenever EVERY field implements
// them. If you add even one `Rc` or `RefCell` field to a struct, the struct
// stops being `Send` or `Sync` automatically -- zero boilerplate needed.

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileStats {
    name: String,
    lines: usize,
    words: usize,
    bytes: usize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Summary {
    files: usize,
    lines: usize,
    words: usize,
    bytes: usize,
}

// A zero-cost compile-time assertion pattern used in real Rust libraries:
// calling `assert_send_and_sync::<T>()` guarantees at compile time that `T`
// satisfies both `Send` and `Sync`. If someone later adds an `Rc` or `RefCell`
// field by mistake, the build fails immediately.
fn assert_send_and_sync<T: Send + Sync>() {}

// Count lines, whitespace-separated words, and bytes in text.
// Normalizing `\r\n` by using `.lines()` ensures consistent line counts on
// Linux, macOS, and Windows.
fn measure_text(name: String, content: &str) -> FileStats {
    let lines = content.lines().count();
    let words = content.split_whitespace().count();
    // Normalize CRLF -> LF byte count only if callers want raw bytes; here we
    // report the actual byte length of the string read from disk. Because our
    // repo enforces LF via `.gitattributes`, sample files have identical byte
    // lengths across all three OSes.
    let bytes = content.len();
    FileStats {
        name,
        lines,
        words,
        bytes,
    }
}

fn analyze_single_file(path: &Path) -> Result<FileStats, String> {
    let content = fs::read_to_string(path)
        .map_err(|err| format!("failed to read '{}': {err}", path.display()))?;
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    Ok(measure_text(name, &content))
}

// Parallel file analyzer using dynamic work stealing:
// - `paths: &[PathBuf]` is `&[T]` where `PathBuf: Sync`, so scoped threads
//   borrow it directly with zero cloning.
// - `AtomicUsize` is `Sync`, so every worker calls `fetch_add(1, ...)` to grab
//   the next unread file index cleanly without a lock.
// - `Mutex<Vec<Result<FileStats, String>>>` is `Sync`, letting workers push
//   each finished file's result safely.
fn analyze_files_parallel(
    paths: &[PathBuf],
    worker_count: usize,
) -> Result<Vec<FileStats>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }

    let workers = worker_count.clamp(1, paths.len());
    let next_index = AtomicUsize::new(0);
    let collected: Mutex<Vec<(usize, Result<FileStats, String>)>> =
        Mutex::new(Vec::with_capacity(paths.len()));

    thread::scope(|scope| {
        for _ in 0..workers {
            let paths_ref = paths;
            let cursor_ref = &next_index;
            let collected_ref = &collected;
            scope.spawn(move || {
                loop {
                    let idx = cursor_ref.fetch_add(1, Ordering::Relaxed);
                    if idx >= paths_ref.len() {
                        break;
                    }
                    let outcome = analyze_single_file(&paths_ref[idx]);
                    collected_ref
                        .lock()
                        .expect("results mutex should not be poisoned")
                        .push((idx, outcome));
                }
            });
        }
    });

    let mut pairs = collected
        .into_inner()
        .expect("results mutex should not be poisoned");
    // Sort by original argument index so output order is always deterministic.
    pairs.sort_by_key(|(idx, _)| *idx);

    let mut stats = Vec::with_capacity(pairs.len());
    for (_, outcome) in pairs {
        stats.push(outcome?);
    }
    Ok(stats)
}

fn summarize(stats: &[FileStats]) -> Summary {
    let mut total = Summary {
        files: stats.len(),
        ..Summary::default()
    };
    for item in stats {
        total.lines += item.lines;
        total.words += item.words;
        total.bytes += item.bytes;
    }
    total
}

fn run_cli(args: &[String]) -> Result<(), String> {
    assert_send_and_sync::<FileStats>();
    assert_send_and_sync::<Arc<FileStats>>();
    assert_send_and_sync::<AtomicUsize>();
    assert_send_and_sync::<Mutex<Vec<FileStats>>>();
    println!(
        "Marker checks passed: FileStats, Arc<FileStats>, AtomicUsize, and Mutex<Vec<FileStats>> are Send + Sync."
    );

    let paths: Vec<PathBuf> = if args.is_empty() {
        vec![
            PathBuf::from("lessons/50-send-and-sync/samples/alpha.txt"),
            PathBuf::from("lessons/50-send-and-sync/samples/beta.txt"),
            PathBuf::from("lessons/50-send-and-sync/samples/gamma.txt"),
        ]
    } else {
        args.iter().map(PathBuf::from).collect()
    };

    let stats = analyze_files_parallel(&paths, 3)?;
    for item in &stats {
        println!(
            "{}: {} lines, {} words, {} bytes",
            item.name, item.lines, item.words, item.bytes
        );
    }
    let total = summarize(&stats);
    println!(
        "Total ({} files): {} lines, {} words, {} bytes",
        total.files, total.lines, total.words, total.bytes
    );
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(err) = run_cli(&args) {
        eprintln!("error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. `Send` means a type can safely move to another thread; `Sync` means `&T`
//    can safely be shared across threads (`T: Sync` iff `&T: Send`).
// 2. Both are auto traits: structs and enums implement them automatically when
//    all their fields do, and lose them automatically if any field opts out
//    (such as `Rc<T>` or `RefCell<T>`).
// 3. `RefCell<T>` is `Send` (moving sole ownership to another thread is fine)
//    but NOT `Sync` (sharing `&RefCell<T>` via `Arc` is rejected with `E0277`).
// 4. Combining `&[PathBuf]`, `AtomicUsize`, and `Mutex<Vec<_>>` inside
//    `thread::scope` builds a fast, deterministic work-stealing file analyzer.

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn assert_send<T: Send>() {}

    #[test]
    fn marker_trait_guarantees_hold_at_compile_time() {
        assert_send_and_sync::<FileStats>();
        assert_send_and_sync::<Summary>();
        assert_send_and_sync::<Arc<FileStats>>();
        assert_send_and_sync::<Mutex<String>>();
        // `RefCell<i32>` IS `Send` (even though it is not `Sync`).
        assert_send::<RefCell<i32>>();
    }

    #[test]
    fn measure_text_counts_lines_words_and_bytes() {
        let stats = measure_text("note.txt".to_string(), "hello world\nsecond line\n");
        assert_eq!(
            stats,
            FileStats {
                name: "note.txt".to_string(),
                lines: 2,
                words: 4,
                bytes: 24,
            }
        );
    }

    #[test]
    fn analyze_files_parallel_processes_real_files_and_preserves_order() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples");
        let paths = vec![
            base.join("gamma.txt"),
            base.join("alpha.txt"),
            base.join("beta.txt"),
        ];
        let stats = analyze_files_parallel(&paths, 3).expect("sample files should read cleanly");
        let names: Vec<&str> = stats.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["gamma.txt", "alpha.txt", "beta.txt"]);

        let total = summarize(&stats);
        assert_eq!(total.files, 3);
        assert_eq!(total.lines, 6);
        assert_eq!(total.words, 27);
        assert_eq!(total.bytes, 187);
    }

    #[test]
    fn analyze_files_parallel_returns_clean_error_for_missing_file() {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples");
        let paths = vec![base.join("alpha.txt"), base.join("missing-file.txt")];
        let err = analyze_files_parallel(&paths, 2).expect_err("missing file must return Err");
        assert!(err.contains("missing-file.txt"));
    }
}
