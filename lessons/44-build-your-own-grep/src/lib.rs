//! # Lesson 44: Build Your Own `grep`
//!
//! Part 5: Building Programs. First published 2026-12-09.
//!
//! Combine `clap` argument parsing, recursive directory traversal, buffered
//! line-by-line file reading, terminal detection (`IsTerminal`) for ANSI color
//! output, and Unix-standard exit codes (`0` = match, `1` = no match, `2` =
//! error) into a real cross-platform search tool.
//!
//! Run it with: `cargo run -p l44-build-your-own-grep -- -r -i -n rust lessons/44-build-your-own-grep/samples`

// --- LESSON START ---

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use clap::{Parser, ValueEnum};

// ANSI ESCAPE CODES turn matched text bold red (`\x1b[1;31m`) and reset color
// back to normal (`\x1b[0m`). We only emit them when writing to a real
// terminal (or when the user passes `--color always`), never when piped into
// another program or redirected to a file.
pub const ANSI_BOLD_RED: &str = "\x1b[1;31m";
pub const ANSI_RESET: &str = "\x1b[0m";

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorMode {
    /// Highlight matches only when stdout is an interactive terminal.
    Auto,
    /// Always emit ANSI color codes.
    Always,
    /// Never emit ANSI color codes.
    Never,
}

impl ColorMode {
    #[must_use]
    pub fn should_color(self, stdout_is_terminal: bool, no_color_env: bool) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Auto => stdout_is_terminal && !no_color_env,
        }
    }
}

/// Search files or directories for lines containing a pattern.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "rgrep", version, about)]
pub struct Cli {
    /// Plain-text substring to search for.
    pub query: String,

    /// One or more files or directories to search.
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,

    /// Match ASCII/Unicode text case-insensitively.
    #[arg(short, long)]
    pub ignore_case: bool,

    /// Print 1-based line numbers before each matching line.
    #[arg(short = 'n', long)]
    pub line_number: bool,

    /// Walk directories recursively.
    #[arg(short, long)]
    pub recursive: bool,

    /// Control ANSI color highlighting (`auto`, `always`, `never`).
    #[arg(long, value_enum, default_value_t = ColorMode::Auto)]
    pub color: ColorMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchOutcome {
    pub matches: usize,
    pub errors: usize,
}

impl SearchOutcome {
    // Standard `grep` exit-code contract:
    //   0 = at least one match found (and no I/O errors)
    //   1 = no matches found (not an error!)
    //   2 = an I/O or usage error occurred
    #[must_use]
    pub fn exit_code(self) -> u8 {
        if self.errors > 0 {
            2
        } else if self.matches > 0 {
            0
        } else {
            1
        }
    }
}

/// Highlights every non-overlapping match of `query` in `line` if present.
/// Returns `None` if `line` does not contain `query` (or if `query` is empty).
#[must_use]
pub fn format_matching_line(
    line: &str,
    query: &str,
    ignore_case: bool,
    use_color: bool,
) -> Option<String> {
    if query.is_empty() {
        return None;
    }

    if !ignore_case {
        if !line.contains(query) {
            return None;
        }
        if !use_color {
            return Some(line.to_string());
        }
        let highlighted = line.replace(query, &format!("{ANSI_BOLD_RED}{query}{ANSI_RESET}"));
        return Some(highlighted);
    }

    // For ASCII case-insensitive highlighting, search on ASCII-lowercased copies
    // so byte indices stay 1-to-1 with the original `line` (preserving original
    // capitalization in the highlighted output).
    if line.is_ascii() && query.is_ascii() {
        let lower_line = line.to_ascii_lowercase();
        let lower_query = query.to_ascii_lowercase();
        let mut start = 0;
        let mut out = String::new();
        let mut found = false;

        while let Some(rel) = lower_line[start..].find(&lower_query) {
            found = true;
            let hit_start = start + rel;
            let hit_end = hit_start + lower_query.len();
            if use_color {
                out.push_str(&line[start..hit_start]);
                out.push_str(ANSI_BOLD_RED);
                out.push_str(&line[hit_start..hit_end]);
                out.push_str(ANSI_RESET);
            }
            start = hit_end;
        }

        if !found {
            return None;
        }
        if use_color {
            out.push_str(&line[start..]);
            return Some(out);
        }
        return Some(line.to_string());
    }

    // Unicode fallback: check containment on lowercased text cleanly.
    if line.to_lowercase().contains(&query.to_lowercase()) {
        Some(line.to_string())
    } else {
        None
    }
}

/// Recursive DIRECTORY TRAVERSAL collecting files in deterministic sorted order.
///
/// # Errors
///
/// Returns an `io::Error` if `path` cannot be accessed or if `path` is a
/// directory when `recursive` is `false`.
pub fn collect_target_files(path: &Path, recursive: bool) -> io::Result<Vec<PathBuf>> {
    let meta = fs::metadata(path)?;
    if meta.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    if meta.is_dir() {
        if !recursive {
            return Err(io::Error::other(format!(
                "'{}' is a directory (pass -r to search recursively)",
                path.display()
            )));
        }
        let mut files = Vec::new();
        walk_dir_sorted(path, &mut files)?;
        return Ok(files);
    }
    Ok(Vec::new())
}

fn walk_dir_sorted(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut entries: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir)? {
        entries.push(entry?.path());
    }
    // Sort so results appear in identical order across Linux, macOS, and Windows.
    entries.sort();

    for path in entries {
        let meta = fs::metadata(&path)?;
        if meta.is_dir() {
            walk_dir_sorted(&path, out)?;
        } else if meta.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

/// Options controlling how lines are matched and formatted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchOptions<'a> {
    pub query: &'a str,
    pub ignore_case: bool,
    pub line_number: bool,
    pub use_color: bool,
}

/// Searches one `BufRead` stream line by line, writing matches to `out`.
///
/// # Errors
///
/// Returns an `io::Error` if reading or writing fails.
pub fn search_stream<R: BufRead, W: Write>(
    mut reader: R,
    label: Option<&str>,
    opts: &SearchOptions<'_>,
    out: &mut W,
) -> io::Result<usize> {
    let mut buf = Vec::new();
    let mut line_idx: usize = 0;
    let mut matches: usize = 0;

    loop {
        buf.clear();
        let n = reader.read_until(b'\n', &mut buf)?;
        if n == 0 {
            break;
        }
        line_idx += 1;

        // Skip non-UTF-8 (likely binary) lines without aborting the search.
        let Ok(raw_line) = std::str::from_utf8(&buf) else {
            continue;
        };
        let clean = raw_line.trim_end_matches(['\r', '\n']);

        if let Some(rendered) =
            format_matching_line(clean, opts.query, opts.ignore_case, opts.use_color)
        {
            matches += 1;
            if let Some(name) = label {
                write!(out, "{name}:")?;
            }
            if opts.line_number {
                write!(out, "{line_idx}:")?;
            }
            writeln!(out, "{rendered}")?;
        }
    }

    Ok(matches)
}

/// Runs the search across every path in `cli`, writing matches to `out` and
/// diagnostics to `err_out`.
pub fn run_search<W: Write, E: Write>(
    cli: &Cli,
    use_color: bool,
    out: &mut W,
    err_out: &mut E,
) -> SearchOutcome {
    let mut all_files = Vec::new();
    let mut errors: usize = 0;

    for path in &cli.paths {
        match collect_target_files(path, cli.recursive) {
            Ok(mut found) => all_files.append(&mut found),
            Err(err) => {
                errors += 1;
                let _ = writeln!(err_out, "rgrep: {}: {err}", path.display());
            }
        }
    }

    let show_filename = all_files.len() > 1 || cli.recursive;
    let opts = SearchOptions {
        query: &cli.query,
        ignore_case: cli.ignore_case,
        line_number: cli.line_number,
        use_color,
    };
    let mut matches: usize = 0;

    for file_path in &all_files {
        match File::open(file_path) {
            Ok(file) => {
                let reader = BufReader::new(file);
                let label_string = file_path.display().to_string();
                let label = show_filename.then_some(label_string.as_str());
                match search_stream(reader, label, &opts, out) {
                    Ok(count) => matches += count,
                    Err(err) => {
                        errors += 1;
                        let _ = writeln!(err_out, "rgrep: {}: {err}", file_path.display());
                    }
                }
            }
            Err(err) => {
                errors += 1;
                let _ = writeln!(err_out, "rgrep: {}: {err}", file_path.display());
            }
        }
    }

    SearchOutcome { matches, errors }
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. Real CLI search tools follow standard exit codes: `0` when matches are
//    found, `1` when no matches are found, and `2` on I/O or CLI errors.
// 2. Use `std::io::IsTerminal` (`io::stdout().is_terminal()`) and respect
//    `NO_COLOR` so ANSI ESCAPE CODES only appear on interactive terminals.
// 3. Sort `fs::read_dir` entries during recursive DIRECTORY TRAVERSAL so
//    output is deterministic across Linux, macOS, and Windows.
// 4. Streaming lines with `BufRead::read_until(b'\n', &mut buf)` avoids
//    loading huge files into RAM and lets you skip non-UTF-8 binary lines
//    cleanly without panicking.

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn color_mode_respects_terminal_and_no_color() {
        assert!(ColorMode::Auto.should_color(true, false));
        assert!(!ColorMode::Auto.should_color(false, false));
        assert!(!ColorMode::Auto.should_color(true, true));
        assert!(ColorMode::Always.should_color(false, true));
        assert!(!ColorMode::Never.should_color(true, false));
    }

    #[test]
    fn format_matching_line_highlights_preserving_original_case() {
        assert_eq!(
            format_matching_line("hello world", "xyz", false, true),
            None
        );
        assert_eq!(
            format_matching_line("Rust and rust", "rust", true, true),
            Some(format!(
                "{ANSI_BOLD_RED}Rust{ANSI_RESET} and {ANSI_BOLD_RED}rust{ANSI_RESET}"
            ))
        );
        assert_eq!(
            format_matching_line("Rust and rust", "rust", false, false),
            Some(String::from("Rust and rust"))
        );
    }

    #[test]
    fn search_stream_handles_crlf_line_numbers_and_binary_bytes() -> io::Result<()> {
        let mut input: &[u8] = b"first line\r\nmatch Rust here\r\n\xff\xfe binary\nmatch RUST\n";
        let mut out = Vec::new();
        let opts = SearchOptions {
            query: "rust",
            ignore_case: true,
            line_number: true,
            use_color: false,
        };
        let count = search_stream(&mut input, Some("a.txt"), &opts, &mut out)?;
        assert_eq!(count, 2);
        let text = String::from_utf8(out).expect("utf-8 output");
        assert_eq!(text, "a.txt:2:match Rust here\na.txt:4:match RUST\n");
        Ok(())
    }

    #[test]
    fn exit_codes_follow_grep_convention() {
        assert_eq!(
            SearchOutcome {
                matches: 3,
                errors: 0
            }
            .exit_code(),
            0
        );
        assert_eq!(
            SearchOutcome {
                matches: 0,
                errors: 0
            }
            .exit_code(),
            1
        );
        assert_eq!(
            SearchOutcome {
                matches: 3,
                errors: 1
            }
            .exit_code(),
            2
        );
    }
}
