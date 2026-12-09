//! # Lesson 41: Command-Line Arguments
//!
//! Part 5: Building Programs. First published 2026-12-09.
//!
//! Every command-line tool receives arguments from the operating system. In
//! this lesson you will first inspect raw arguments with `std::env::args()`,
//! see where manual parsing breaks down, and then switch to `clap`'s derive
//! API for typed arguments, automatic `--help` output, `ValueEnum` choices,
//! custom validation, and clean unit tests with `try_parse_from`.
//!
//! Run it with: `cargo run -p l41-command-line-arguments -- --repeat 3 --style upper "hello rust"`

// --- LESSON START ---

use clap::{Parser, ValueEnum};

// =========================================================================
// 1. Raw arguments with `std::env::args()`
// =========================================================================
//
// `std::env::args()` returns an iterator of UTF-8 `String` values passed to
// your program. Element 0 (`args[0]`) is ALWAYS the executable path or name
// chosen by the caller; user arguments start at index 1.
//
// Rather than calling `std::env::args()` deep inside parsing code, accept a
// slice or iterator so you can unit-test parsing without spawning processes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualRequest {
    pub message: String,
    pub repeat: usize,
}

pub fn parse_manual_args(raw_args: &[&str]) -> Result<ManualRequest, String> {
    // Skip index 0 (the program name).
    let user_args = raw_args.get(1..).unwrap_or(&[]);
    let Some(&message) = user_args.first() else {
        return Err(String::from("usage: program <message> [repeat]"));
    };

    let repeat = match user_args.get(1) {
        None => 1,
        Some(raw_n) => {
            let n: usize = raw_n
                .parse()
                .map_err(|_| format!("invalid repeat count '{raw_n}'"))?;
            if n == 0 {
                return Err(String::from("repeat count must be at least 1"));
            }
            n
        }
    };

    Ok(ManualRequest {
        message: message.to_string(),
        repeat,
    })
}

// Hand-rolled argument parsing is fine for one POSITIONAL ARGUMENT, but real
// CLI tools quickly need named COMMAND-LINE FLAGS (`-r`, `--repeat`), default
// values, `--help`, typo suggestions, and clear EXIT CODES on bad input.

// =========================================================================
// 2. Declarative CLI parsing with `clap` (`features = ["derive"]`)
// =========================================================================
//
// In `Cargo.toml`, crates can expose optional FEATURE FLAGS. For `clap`, we
// enable `features = ["derive"]` so we can write `#[derive(Parser)]` and
// `#[derive(ValueEnum)]` directly on our own structs and enums.
// Docs: https://docs.rs/clap
//
// Notice how `///` doc comments on fields become the `--help` descriptions!

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TextStyle {
    /// Leave the message unchanged.
    Plain,
    /// Convert every character to UPPERCASE.
    Upper,
    /// Convert every character to lowercase.
    Lower,
}

// A custom validator function passed to `#[arg(value_parser = ...)]`.
// Returning `Err(String)` causes `clap` to print a formatted error message
// and exit with status code 2 automatically.
pub fn parse_repeat_count(raw: &str) -> Result<usize, String> {
    let n: usize = raw
        .parse()
        .map_err(|_| format!("'{raw}' is not a valid positive integer"))?;
    if !(1..=20).contains(&n) {
        return Err(format!("repeat count must be between 1 and 20, got {n}"));
    }
    Ok(n)
}

/// Repeat and style a message from the command line.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "echo-banner", version, about)]
pub struct Cli {
    /// The message to print.
    pub message: String,

    /// How many times to print the message (1..=20).
    #[arg(short, long, default_value_t = 1, value_parser = parse_repeat_count)]
    pub repeat: usize,

    /// Text transformation applied to each line.
    #[arg(short, long, value_enum, default_value_t = TextStyle::Plain)]
    pub style: TextStyle,

    /// Prefix each line with its 1-based line number (`1: ...`).
    #[arg(short, long)]
    pub numbered: bool,
}

pub fn render_lines(cli: &Cli) -> Vec<String> {
    let styled = match cli.style {
        TextStyle::Plain => cli.message.clone(),
        TextStyle::Upper => cli.message.to_uppercase(),
        TextStyle::Lower => cli.message.to_lowercase(),
    };

    (1..=cli.repeat)
        .map(|i| {
            if cli.numbered {
                format!("{i}: {styled}")
            } else {
                styled.clone()
            }
        })
        .collect()
}

fn main() {
    // `Cli::parse()` reads `std::env::args_os()`, handles `--help` and
    // `--version`, validates every flag, and exits with a helpful message and
    // non-zero EXIT CODE (2) if the user passed bad arguments.
    let cli = Cli::parse();
    for line in render_lines(&cli) {
        println!("{line}");
    }
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. `std::env::args()` yields the process arguments starting with the program
//    path at index 0; always guard against missing arguments instead of
//    panicking with `args[1]`.
// 2. Crates can expose optional FEATURE FLAGS in `Cargo.toml` (such as
//    `clap`'s `derive` feature).
// 3. `#[derive(Parser)]` turns a struct's fields and `///` doc comments into a
//    complete CLI with POSITIONAL ARGUMENTS, COMMAND-LINE FLAGS, defaults, and
//    auto-generated `--help` text.
// 4. `#[derive(ValueEnum)]` restricts a flag to a closed set of named choices,
//    and `value_parser` plugs in custom validation functions.
// 5. `Cli::try_parse_from([...])` and `Cli::command().debug_assert()` let unit
//    tests verify CLI parsing and error messages without spawning binaries.

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn clap_definition_passes_internal_debug_assert() {
        // Catches conflicting short flags or malformed clap attributes at test time.
        Cli::command().debug_assert();
    }

    #[test]
    fn manual_parser_handles_valid_and_invalid_slices() {
        assert_eq!(
            parse_manual_args(&["prog", "hi"]),
            Ok(ManualRequest {
                message: String::from("hi"),
                repeat: 1,
            })
        );
        assert_eq!(
            parse_manual_args(&["prog", "hi", "3"]),
            Ok(ManualRequest {
                message: String::from("hi"),
                repeat: 3,
            })
        );
        assert!(parse_manual_args(&["prog"]).is_err());
        assert!(parse_manual_args(&["prog", "hi", "0"]).is_err());
        assert!(parse_manual_args(&["prog", "hi", "nope"]).is_err());
    }

    #[test]
    fn clap_parses_defaults_and_flags() {
        let defaults = Cli::try_parse_from(["echo-banner", "hello"]).expect("valid defaults");
        assert_eq!(defaults.message, "hello");
        assert_eq!(defaults.repeat, 1);
        assert_eq!(defaults.style, TextStyle::Plain);
        assert!(!defaults.numbered);
        assert_eq!(render_lines(&defaults), vec!["hello"]);

        let styled = Cli::try_parse_from([
            "echo-banner",
            "-r",
            "2",
            "--style",
            "upper",
            "--numbered",
            "hello",
        ])
        .expect("valid flags");
        assert_eq!(render_lines(&styled), vec!["1: HELLO", "2: HELLO"]);
    }

    #[test]
    fn clap_rejects_out_of_range_repeat_and_unknown_flags() {
        let zero_err = Cli::try_parse_from(["echo-banner", "--repeat", "0", "hello"])
            .expect_err("repeat 0 must fail");
        assert!(
            zero_err
                .to_string()
                .contains("repeat count must be between 1 and 20")
        );

        let too_high = Cli::try_parse_from(["echo-banner", "--repeat", "21", "hello"])
            .expect_err("repeat 21 must fail");
        assert!(too_high.to_string().contains("between 1 and 20"));

        let unknown = Cli::try_parse_from(["echo-banner", "--bogus", "hello"])
            .expect_err("unknown flag must fail");
        assert!(unknown.to_string().contains("--bogus"));
    }
}
