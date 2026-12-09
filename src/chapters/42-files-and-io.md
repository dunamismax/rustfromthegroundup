# Lesson 42: Files and I/O

> **What you'll learn:** cross-platform paths with `Path` and `PathBuf`, opening and creating files with `std::fs::File`, buffered reading and writing with `BufReader` and `BufWriter`, why explicit `flush()` matters, and checking every `io::Result` without panicking.
>
> **Before you start:** [Lesson 17: Drop and Cleanup](17-drop-and-cleanup.md), [Lesson 39: Testing](39-testing.md), and [Lesson 40: Error Types](40-error-types.md).

Real programs read and write files on disk, and file systems differ subtly
across Linux, macOS, and Windows (path separators, `\r\n` vs `\n` line endings,
and file permissions). (If you came from the C course, compare this with
[Lesson 14 of C From The Ground Up](https://cfromthegroundup.com/lessons/14-file-io):
where C requires manual `fclose(fp)` on every exit path, Rust's `File` closes
itself automatically via `Drop`.)

## `Path` and `PathBuf`

File paths in Rust mirror `&str` and `String`:

- **`&Path`** is a borrowed path slice. Prefer `&Path` for function parameters
  so callers can pass a `&PathBuf`, `&Path`, or `Path::new("notes.txt")`.
- **`PathBuf`** is an owned, heap-allocated path you build with `.join(...)`.

Always combine segments with `.join(...)` rather than string formatting with
`"/"` so Windows gets native separators and trailing slashes never double up.
Inspect pieces with `.file_name()`, `.extension()` (which omits the dot),
`.parent()`, and `.with_extension("csv")`.

## Buffered I/O: `BufReader`, `BufWriter`, and Explicit `flush()`

Every unbuffered read or write on a `File` triggers an operating-system call.
Wrapping a `File` in `BufReader` or `BufWriter` batches many tiny reads or
writes in a memory buffer:

- **Streaming reads (`BufReader`):** calling `reader.read_line(&mut line)?`
  inside a loop reuses one `String` buffer instead of loading a huge file into
  memory all at once, and `.trim()` handles both `\n` and `\r\n` cleanly.
- **Checking `flush()` on `BufWriter`:** although `BufWriter` tries to flush
  remaining bytes when dropped, `Drop::drop` cannot return a `Result`. Any
  disk-full or I/O error during drop would be silently lost unless you call
  `writer.flush()?` explicitly before returning.

## Full Source

```rust,noplayground
{{#include ../../lessons/42-files-and-io/src/main.rs}}
```

## Run It

Run the self-contained demo (writes to a temporary directory, reads back, and
cleans up):

```sh
cargo run -p l42-files-and-io
```

You should see:

```text
=== 1. Path and PathBuf ===
file_name: report.txt
extension: txt
with_extension: report.csv

=== 2. Writing with BufWriter + flush() ===
wrote 4 lines

=== 3. Reading line by line with BufReader ===
total lines: 4, non-empty: 3, words: 13
```

You can also inspect an existing file or see the clean error on a missing file:

```sh
cargo run -p l42-files-and-io -- lessons/42-files-and-io/samples/notes.txt
cargo run -p l42-files-and-io -- lessons/42-files-and-io/samples/does-not-exist.txt
```

## Check Yourself

<!-- course:quiz 42-files-and-io -->

## Try It Yourself

### Exercise 1: Cross-Platform Path Helpers

Implement two helpers using `std::path::{Path, PathBuf}`:
- `backup_path(original: &Path) -> Option<PathBuf>`: appends `".bak"` to the
  file name while preserving the parent directory (for example
  `logs/app.txt` becomes `logs/app.txt.bak`, and `README` becomes
  `README.bak`). Return `None` if `original.file_name()` is `None`.
- `has_extension_ci(path: &Path, expected: &str) -> bool`: returns `true` if
  `path` has a UTF-8 extension matching `expected` ASCII case-insensitively
  (without a leading dot, e.g. `"txt"` matches `"TXT"` and `"Txt"`).

<!-- course:exercise 42-files-and-io/1-path-helpers -->

### Exercise 2: Filtered Buffered File Copy

Implement `copy_non_empty_lines(src: &Path, dst: &Path) -> io::Result<usize>`:
- Open `src` with `File::open` and wrap it in `BufReader`.
- Create `dst` with `File::create` and wrap it in `BufWriter`.
- Read line by line; skip lines that are empty after `.trim()` (handling
  both `\n` and `\r\n`), and write each non-empty trimmed line followed by
  `\n` to `dst`.
- Explicitly `flush()` the `BufWriter` and return the count of lines written.

<!-- course:exercise 42-files-and-io/2-buffered-line-filter -->

### Exercise 3: Streaming Line and Character Counts

Implement `count_lines_and_chars(path: &Path) -> Result<(usize, usize), String>`:
- Open `path` with `File::open` and stream it with `BufReader` and a reused
  `String` buffer (`read_line`).
- Count total lines and total characters excluding trailing `\r` and `\n`
  line-ending characters on each line (`trim_end_matches(['\r', '\n'])`).
- Return a descriptive `Err` mentioning `path.display()` if opening or
  reading fails (never panic on missing files).

<!-- course:exercise 42-files-and-io/3-safe-file-stats -->
