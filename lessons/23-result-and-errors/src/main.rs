//! # Lesson 23: `Result` and Errors
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Recoverable error handling with `Result<T, E>`, propagating errors cleanly
//! with the `?` operator, returning `Result` from `main`, and knowing when to
//! return an error versus when to panic.
//!
//! Run it with: `cargo run -p l23-result-and-errors`

use std::io::{self, BufRead, Write};

// --- LESSON START ---

// --- Part 1: `Result<T, E>` ---
//
// In Lesson 22 you used `Option<T>` when a value might simply be absent.
// When an operation can FAIL and the caller needs to know WHY it failed, Rust
// uses the RESULT enum (also in the prelude -- no `use` line needed):
//
//   enum Result<T, E> {
//       Ok(T),
//       Err(E),
//   }
//
// `Ok(value)` holds the success value of type `T`.
// `Err(reason)` holds the error value of type `E` (in this lesson, a `String`
// explaining what went wrong; Lesson 40 teaches custom error enums).

#[derive(Debug)]
struct BillSplit {
    people: u32,
    per_person_cents: u32,
    remainder_cents: u32,
}

// A small helper that converts a failed `parse::<u32>()` into a descriptive
// `Result<u32, String>`. Notice it NEVER panics on garbage input.
fn parse_u32_field(text: &str, field_name: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(value) => Ok(value),
        Err(_) => Err(format!(
            "invalid {field_name}: '{text}' is not a whole number"
        )),
    }
}

// --- Part 2: Error Propagation With the `?` Operator ---
//
// Writing nested `match` blocks for every step that can fail gets repetitive.
// The QUESTION MARK OPERATOR (`?`) handles ERROR PROPAGATION in one character:
//
//   let total = parse_u32_field(total_str, "total")?;
//
// If the expression is `Ok(v)`, `?` evaluates to `v` and execution continues.
// If it is `Err(e)`, `?` IMMEDIATELY returns `Err(e)` from the enclosing
// function! Because `?` returns early, you can only use it inside a function
// whose return type is `Result` (or `Option`).
fn parse_and_split(line: &str) -> Result<BillSplit, String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(String::from(
            "expected '<total_cents> <people>', got an empty line",
        ));
    }

    let mut parts = trimmed.split_whitespace();
    let Some(total_str) = parts.next() else {
        return Err(String::from("missing total amount"));
    };
    let Some(people_str) = parts.next() else {
        return Err(String::from(
            "missing number of people (expected two numbers)",
        ));
    };
    if parts.next().is_some() {
        return Err(String::from(
            "too many values (expected only total and people)",
        ));
    }

    let total_cents = parse_u32_field(total_str, "total")?;
    let people = parse_u32_field(people_str, "people")?;

    if people == 0 {
        return Err(String::from("cannot split a bill among 0 people"));
    }

    Ok(BillSplit {
        people,
        per_person_cents: total_cents / people,
        remainder_cents: total_cents % people,
    })
}

// --- Part 3: When to Return `Result` vs When to Panic ---
//
// Rule of thumb for every lesson from here on:
// - Return `Result` for RECOVERABLE errors caused by the outside world:
//   bad user input, EOF, missing files, invalid numbers, or division by zero.
// - Panic (or use `.expect("invariant")`) ONLY when a program bug breaks an
//   internal invariant that should be impossible if the code is correct.
//
// Reading input can fail with an I/O error OR hit EOF (`0` bytes read). Both
// are normal outside-world conditions, so we return `Result`, never `unwrap()`.
fn run_session(reader: &mut impl BufRead, writer: &mut impl Write) -> Result<(), String> {
    if writeln!(writer, "Enter bill total (cents) and people (e.g. 1000 4):").is_err() {
        return Err(String::from("failed to write prompt"));
    }

    let mut line = String::new();
    let bytes_read = match reader.read_line(&mut line) {
        Ok(n) => n,
        Err(err) => return Err(format!("failed to read input: {err}")),
    };

    if bytes_read == 0 {
        return Err(String::from("no input received (EOF)"));
    }

    let split = parse_and_split(&line)?;

    if writeln!(
        writer,
        "Each of {} people pays {} cents (remainder: {} cents).",
        split.people, split.per_person_cents, split.remainder_cents
    )
    .is_err()
    {
        return Err(String::from("failed to write result"));
    }

    Ok(())
}

// --- Part 4: `main` Returning `Result` ---
//
// `main` itself can return `Result<(), String>`!
// - Returning `Ok(())` exits the program cleanly with exit status 0.
// - Returning `Err(msg)` prints `Error: "..."` to stderr and exits with a
//   non-zero status (1) -- with NO panic and NO backtrace crash.
fn main() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    run_session(&mut reader, &mut writer)?;
    Ok(())
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `Result<T, E>` represents operations that can succeed (`Ok(T)`) or fail
//   with an explanation (`Err(E)`).
// - The `?` operator unwraps `Ok(v)` or returns `Err(e)` early from the
//   enclosing function, keeping error-handling code flat and readable.
// - `fn main() -> Result<(), E>` lets you use `?` in `main` and exit cleanly
//   with a non-zero exit code on failure.
// - Return `Result` for bad input, EOF, or I/O failures; reserve panics for
//   broken internal invariants (bugs).

// Automated tests (`cargo test -p l23-result-and-errors`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{parse_and_split, run_session};

    #[test]
    fn parses_and_splits_valid_input() {
        let split = parse_and_split("1000 4\n").expect("valid input must succeed");
        assert_eq!(split.people, 4);
        assert_eq!(split.per_person_cents, 250);
        assert_eq!(split.remainder_cents, 0);

        let with_rem = parse_and_split("  100   3\r\n").expect("valid CRLF input must succeed");
        assert_eq!(with_rem.per_person_cents, 33);
        assert_eq!(with_rem.remainder_cents, 1);
    }

    #[test]
    fn rejects_bad_input_without_panicking() {
        assert!(parse_and_split("").is_err());
        assert!(parse_and_split("500").is_err());
        assert!(parse_and_split("500 2 9").is_err());
        assert!(parse_and_split("abc 2").is_err());
        assert!(parse_and_split("500 0").is_err());
    }

    #[test]
    fn run_session_handles_valid_garbage_and_eof() {
        // `Vec<u8>::new()` is a growable in-memory byte buffer used as a test output sink (Lesson 24).
        let mut out = Vec::new();
        let mut good: &[u8] = b"250 5\n";
        assert!(run_session(&mut good, &mut out).is_ok());
        let text = String::from_utf8(out).expect("output is valid UTF-8");
        assert!(text.contains("Each of 5 people pays 50 cents (remainder: 0 cents)."));

        let mut err_out = Vec::new();
        let mut bad: &[u8] = b"250 0\n";
        let err = run_session(&mut bad, &mut err_out).expect_err("zero people must return Err");
        assert!(err.contains("0 people"));

        let mut eof_out = Vec::new();
        let mut empty: &[u8] = b"";
        let eof_err = run_session(&mut empty, &mut eof_out).expect_err("EOF must return Err");
        assert!(eof_err.contains("no input received"));
    }
}
