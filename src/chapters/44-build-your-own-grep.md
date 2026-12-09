# Lesson 44: Build Your Own `grep`

> **What you'll learn:** combining `clap`, recursive directory traversal, buffered line streaming (`read_until` so binary files never abort the search), terminal-aware ANSI color highlighting with `std::io::IsTerminal`, and Unix `grep` exit codes (`0`, `1`, `2`).
>
> **Before you start:** [Lesson 41: Command-Line Arguments](41-command-line-arguments.md) and [Lesson 42: Files and I/O](42-files-and-io.md).

In this lesson you put CLI parsing and file I/O together to build `rgrep`, a
fast, cross-platform text-search tool modeled on Unix `grep`. (If you came from
the C course, compare this with
[Lesson 27 of C From The Ground Up](https://cfromthegroundup.com/lessons/27-build-your-own-grep):
here `clap` handles flags cleanly, `std::fs::read_dir` walks directories on
Linux, macOS, and Windows identically, and `std::io::IsTerminal` detects
whether stdout is an interactive terminal without platform-specific `isatty`
calls.)

## Four Details That Separate a Toy from a Real CLI Tool

1. **Standard exit codes (`0`, `1`, `2`):** shell scripts rely on `grep`'s
   three-way exit code: `0` means at least one match was found, `1` means the
   search ran cleanly with zero matches, and `2` means an I/O or usage error
   occurred. Returning `std::process::ExitCode::from(...)` from `main` reports
   the exact code without `std::process::exit` skipping destructors.
2. **Color only on a terminal (`IsTerminal` + `NO_COLOR`):** ANSI escape codes
   (`\x1b[1;31m...\x1b[0m`) look great in a terminal, but corrupt data when
   piped into another command or redirected to a file. Using
   `io::stdout().is_terminal()` and checking `env::var_os("NO_COLOR")` enables
   color in `--color auto` mode only when stdout is a live terminal.
3. **Deterministic directory traversal:** `std::fs::read_dir` yields entries in
   filesystem order, which varies across OSes. Collecting and sorting each
   directory's entries makes search output reproducible everywhere.
4. **Surviving binary files:** calling `read_until(b'\n', &mut buf)` into a
   reused `Vec<u8>` and checking `std::str::from_utf8(&buf)` skips non-UTF-8
   binary lines gracefully instead of aborting the whole search.

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/44-build-your-own-grep/src/lib.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/44-build-your-own-grep/src/main.rs}}
```

## Run It

Search recursively across the bundled sample files (case-insensitive, with line
numbers):

```sh
cargo run -p l44-build-your-own-grep -- -r -i -n rust lessons/44-build-your-own-grep/samples
```

You should see (with `/` on Linux/macOS or `\` on Windows):

```text
lessons/44-build-your-own-grep/samples/guide.txt:1:Rust makes CLI tools fast and safe.
lessons/44-build-your-own-grep/samples/guide.txt:3:Learning RUST pays off quickly.
lessons/44-build-your-own-grep/samples/nested/notes.txt:2:rust streams files with BufReader.
```

Try searching for a term that does not exist (exit code `1`) or passing a
directory without `-r` (exit code `2`):

```sh
cargo run -p l44-build-your-own-grep -- -r nonexistent lessons/44-build-your-own-grep/samples
cargo run -p l44-build-your-own-grep -- rust lessons/44-build-your-own-grep/samples
```

## Check Yourself

<!-- course:quiz 44-build-your-own-grep -->

## Try It Yourself

### Exercise 1: Highlight Non-Overlapping Matches

Implement `highlight_ascii(line: &str, query: &str, ignore_case: bool, use_color: bool) -> Option<String>`:
- Return `None` if `query` is empty or does not appear in `line`.
- When `use_color` is `false`, return `Some(line.to_string())` unchanged if
  at least one match exists.
- When `use_color` is `true`, wrap every non-overlapping match in
  `"\x1b[1;31m"` and `"\x1b[0m"`, preserving the original capitalization of
  `line` even when `ignore_case` is `true`.

<!-- course:exercise 44-build-your-own-grep/1-highlight-matches -->

### Exercise 2: Deterministic Recursive File Collection

Implement `collect_files(root: &Path, recursive: bool) -> io::Result<Vec<PathBuf>>`:
- If `root` is a regular file, return `Ok(vec![root.to_path_buf()])`.
- If `root` is a directory and `recursive` is `false`, return
  `Err(io::Error::other("...is a directory..."))`.
- If `root` is a directory and `recursive` is `true`, walk all nested
  subdirectories and return every regular file path sorted lexicographically.

<!-- course:exercise 44-build-your-own-grep/2-recursive-file-list -->

### Exercise 3: Line Search and `grep` Exit Codes

Implement `search_reader<R: BufRead>(mut reader: R, query: &str, ignore_case: bool) -> io::Result<Vec<(usize, String)>>`
and `grep_exit_code(matches: usize, errors: usize) -> u8`:
- `search_reader` reads lines (stripping trailing `\r` and `\n`) and returns
  1-based `(line_number, line_text)` pairs for every line containing `query`
  (empty `query` matches nothing).
- `grep_exit_code` returns `2` when `errors > 0`, `0` when `matches > 0`,
  and `1` otherwise.

<!-- course:exercise 44-build-your-own-grep/3-grep-exit-code -->
