//! # Lesson 6: Reading Input
//!
//! Part 1: First Steps. First published 2026-12-06.
//!
//! Reading lines from standard input, trimming Windows and Unix line endings,
//! parsing text into numbers with `parse::<T>()`, handling invalid input with
//! `match`, looping until valid input arrives, and stopping cleanly at EOF.
//!
//! Run it with: `cargo run -p l06-reading-input`

// --- LESSON START ---

// `use` brings standard-library items into scope so we can write `io::stdin()`
// instead of `std::io::stdin()` every time. Lesson 27 covers modules and `use`
// in full.
use std::io::{self, BufRead, Write};

// --- Part 1: The Input-Handling Pattern ---
//
// Programs read typed text from STANDARD INPUT (`io::stdin()`).
//
// Notice the two parameters below:
// - `reader: &mut impl BufRead` is anything we can read lines from. `main`
//   passes the real keyboard (`io::stdin().lock()`), while tests pass plain
//   in-memory text so tests run automatically without a terminal.
// - `out: &mut impl Write` is anything we can print text into (`io::stdout()`
//   in `main`, or a byte buffer in tests).
// (Part 2 explains `&mut`, and Lesson 30 explains `impl Trait`.)
fn ask_and_double(reader: &mut impl BufRead, out: &mut impl Write) {
    // A `String` BUFFER holds the text of each line we read. Lesson 7 explains
    // `String` vs `&str` in depth; for now, `String::new()` creates an empty
    // growable text buffer.
    let mut line = String::new();

    loop {
        // `write!` works like `print!`, writing to `out` instead of always
        // writing to the terminal. Flushing ensures the prompt appears before
        // the program pauses waiting for the user to type.
        let _ = write!(out, "Enter a whole number: ");
        let _ = out.flush();

        // Always `.clear()` the buffer before `read_line`: `read_line` APPENDS
        // to the buffer rather than replacing what was already in it!
        line.clear();

        // `read_line` reads up to (and including) the newline character and
        // reports either `Ok(bytes_read)` or `Err(_)`. We inspect that result
        // using PATTERN MATCHING (`match`). Lesson 23 teaches `Result` in full.
        match reader.read_line(&mut line) {
            // 0 bytes read means EOF (End of File): the user closed input
            // (Ctrl+D on Linux/macOS, Ctrl+Z then Enter on Windows) or a pipe
            // ran out of data. Always stop cleanly instead of looping forever!
            Ok(0) => {
                let _ = writeln!(out, "\nEnd of input reached; exiting.");
                return;
            }
            Ok(_) => {}
            Err(_) => {
                let _ = writeln!(out, "\nCould not read input; exiting.");
                return;
            }
        }

        // `.trim()` removes leading and trailing whitespace, including BOTH
        // `\n` (Linux/macOS) and `\r\n` (Windows). Prefer `.trim()` over
        // `.trim_end_matches('\n')` so Windows input never leaves a stray `\r`.
        let trimmed = line.trim();
        if trimmed.is_empty() {
            let _ = writeln!(out, "Please type a whole number (empty line ignored).");
            continue;
        }

        // PARSING converts text into a typed number. Because `.parse()` can
        // produce many numeric types (`i32`, `u8`, `f64`, ...), we tell the
        // compiler which type we want using the TURBOFISH syntax `::<i32>()`.
        // Leaving off the type when the compiler cannot infer it fails with E0284.
        match trimmed.parse::<i32>() {
            Ok(number) => {
                let doubled = number.saturating_mul(2);
                let _ = writeln!(out, "Double of {number} is {doubled}.");
                return;
            }
            Err(_) => {
                let _ = writeln!(out, "'{trimmed}' is not a whole number. Please try again.");
            }
        }
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();

    ask_and_double(&mut reader, &mut writer);
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `read_line(&mut line)` appends the next line from standard input into a
//   `String` buffer -- always call `line.clear()` at the top of a loop.
// - `Ok(0)` from `read_line` signals EOF; handle it cleanly so your program
//   never loops forever on closed input.
// - Use `.trim()` (not `.trim_end_matches('\n')`) so both `\n` and Windows
//   `\r\n` line endings are stripped cleanly.
// - `.parse::<T>()` uses turbofish syntax (`::<i32>()`) to specify the target
//   type; omitting the type when it cannot be inferred triggers `E0284`.
// - Match on `Ok(val)` and `Err(_)` so bad user input prints a helpful message
//   and retries instead of crashing.
// - Accepting `&mut impl BufRead` keeps interactive logic easy to test without
//   typing into a terminal.

// Automated tests (`cargo test -p l06-reading-input`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::ask_and_double;

    // Helper that feeds canned text into `ask_and_double` and returns the
    // printed output as a `String`. (`Vec::new()` is a growable byte buffer
    // covered in Lesson 24.)
    fn run_with_input(input: &str) -> String {
        let mut reader = input.as_bytes();
        let mut out = Vec::new();
        ask_and_double(&mut reader, &mut out);
        String::from_utf8(out).expect("lesson output is always valid ASCII/UTF-8")
    }

    #[test]
    fn doubles_valid_number() {
        let output = run_with_input("21\n");
        assert!(output.contains("Double of 21 is 42."));
    }

    #[test]
    fn retries_after_garbage_and_empty_lines_including_crlf() {
        let output = run_with_input("\n  \r\nnope\r\n-15\r\n");
        assert!(output.contains("Please type a whole number"));
        assert!(output.contains("'nope' is not a whole number."));
        assert!(output.contains("Double of -15 is -30."));
    }

    #[test]
    fn exits_cleanly_on_immediate_eof() {
        let output = run_with_input("");
        assert!(output.contains("End of input reached; exiting."));
    }

    #[test]
    fn exits_cleanly_on_garbage_followed_by_eof() {
        let output = run_with_input("abc\n");
        assert!(output.contains("'abc' is not a whole number."));
        assert!(output.contains("End of input reached; exiting."));
    }
}
