//! # Lesson 39: Testing
//!
//! Part 5: Building Programs. First published 2026-12-09.
//!
//! Automated testing is built straight into Cargo and `rustc`. In this lesson
//! you will organize unit tests inside `#[cfg(test)]`, write integration tests
//! in `tests/`, verify documentation examples with doc tests, use the full
//! `assert!` macro family and `#[should_panic]`, and test input-reading code
//! deterministically through `impl BufRead`.
//!
//! Run it with: `cargo run -p l39-testing`
//! Run all tests (unit, integration, and doc tests) with: `cargo test -p l39-testing`

// --- LESSON START ---

use std::io::{BufRead, Write};

// Up to Lesson 38, every lesson ended with a small `#[cfg(test)] mod tests`
// block. Now we examine Rust's testing machinery properly.
//
// `cargo test` compiles and runs a built-in TEST HARNESS that discovers three
// kinds of tests in a library + binary crate:
//
// 1. UNIT TESTS live in the same file as the code they test, inside a
//    `#[cfg(test)] mod tests` block. Because `tests` is a child module, it can
//    call private helpers as well as `pub` items.
// 2. INTEGRATION TESTS live in separate `.rs` files under `tests/`. Cargo
//    compiles each file as its own external crate, so integration tests can
//    only call your crate's `pub` API -- just like a real user.
// 3. DOC TESTS are Rust code blocks inside `///` documentation comments.
//    `cargo test` compiles and runs them so documentation examples never rot.

/// A validated student score between `0` and `100` inclusive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreEntry {
    pub name: String,
    pub score: u8,
}

/// Converts a `0..=100` numeric score into a letter grade.
///
/// The code block below is a DOC TEST: `cargo test` compiles and executes it
/// against the public `l39_testing` crate automatically.
///
/// # Examples
///
/// ```
/// use l39_testing::letter_grade;
///
/// assert_eq!(letter_grade(95), 'A');
/// assert_eq!(letter_grade(82), 'B');
/// assert_eq!(letter_grade(50), 'F');
/// ```
#[must_use]
pub fn letter_grade(score: u8) -> char {
    match score {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        _ => 'F',
    }
}

/// Computes `passed / total` as a whole percentage (`0..=100`).
///
/// Some invariants represent programmer bugs rather than bad user input
/// (Lesson 23). Documenting and testing them with `#[should_panic]` guarantees
/// the invariant stays enforced.
///
/// # Panics
///
/// Panics if `total == 0` or if `passed > total`.
///
/// # Examples
///
/// ```
/// use l39_testing::pass_rate_percent;
///
/// assert_eq!(pass_rate_percent(3, 4), 75);
/// ```
#[must_use]
pub fn pass_rate_percent(passed: usize, total: usize) -> u8 {
    assert!(total > 0, "total must be greater than zero");
    assert!(
        passed <= total,
        "passed ({passed}) cannot exceed total ({total})"
    );
    let pct = (passed * 100) / total;
    u8::try_from(pct).expect("passed <= total implies percentage fits in 0..=100")
}

// A private helper function. External callers and files under `tests/` cannot
// call `apply_bonus`, but our UNIT TEST module below can test its edge cases
// directly.
fn apply_bonus(score: u8, bonus: u8) -> u8 {
    score.saturating_add(bonus).min(100)
}

/// Parses one `"Name: score"` line into a [`ScoreEntry`].
///
/// # Errors
///
/// Returns a descriptive error string if the colon separator is missing, the
/// name is blank, the score is not an integer, or the score is outside
/// `0..=100`.
///
/// # Examples
///
/// ```
/// use l39_testing::{ScoreEntry, parse_score_line};
///
/// let entry = parse_score_line("Ada: 94")?;
/// assert_eq!(entry, ScoreEntry { name: String::from("Ada"), score: 94 });
/// # Ok::<(), String>(())
/// ```
pub fn parse_score_line(line: &str) -> Result<ScoreEntry, String> {
    let Some((raw_name, raw_score)) = line.split_once(':') else {
        return Err(String::from("expected 'Name: score'"));
    };

    let name = raw_name.trim();
    if name.is_empty() {
        return Err(String::from("name cannot be empty"));
    }

    let score_text = raw_score.trim();
    let score: i32 = score_text
        .parse()
        .map_err(|_| format!("invalid score '{score_text}'"))?;

    if !(0..=100).contains(&score) {
        return Err(format!("score {score} must be between 0 and 100"));
    }

    let score_u8 = u8::try_from(score).expect("0..=100 always fits in u8");
    Ok(ScoreEntry {
        name: name.to_string(),
        score: score_u8,
    })
}

/// Summary metrics produced by [`summarize_scores`].
#[derive(Debug, Clone, PartialEq)]
pub struct GradeSummary {
    pub count: usize,
    pub passed: usize,
    pub average: f64,
}

/// Reads `"Name: score"` lines from any `BufRead` source, writes graded lines
/// and a summary to `writer`, and returns the computed [`GradeSummary`].
///
/// Accepting `impl BufRead` and `impl Write` instead of hard-coding
/// `io::stdin()` / `io::stdout()` makes I/O code trivial to test in memory
/// with byte slices (`&b"..."[..]`) and `Vec<u8>`.
///
/// # Errors
///
/// Returns an error string only if reading from `reader` or writing to
/// `writer` fails at the I/O layer. Malformed lines are reported to `writer`
/// and skipped without panicking.
pub fn summarize_scores<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
) -> Result<Option<GradeSummary>, String> {
    writeln!(
        writer,
        "Score Grader (enter 'Name: score' per line; blank line or EOF to finish)"
    )
    .map_err(|e| format!("failed to write banner: {e}"))?;

    let mut line = String::new();
    let mut line_num: usize = 0;
    let mut count: usize = 0;
    let mut passed: usize = 0;
    let mut total_points: u64 = 0;

    loop {
        line.clear();
        let bytes = reader
            .read_line(&mut line)
            .map_err(|e| format!("failed to read input: {e}"))?;
        if bytes == 0 {
            break; // EOF
        }
        line_num += 1;

        // `trim()` strips both `\n` (Linux/macOS) and `\r\n` (Windows).
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }

        match parse_score_line(trimmed) {
            Ok(entry) => {
                let adjusted = apply_bonus(entry.score, 0);
                let grade = letter_grade(adjusted);
                count += 1;
                if adjusted >= 60 {
                    passed += 1;
                }
                total_points += u64::from(adjusted);
                writeln!(writer, "{}: {} ({grade})", entry.name, adjusted)
                    .map_err(|e| format!("failed to write grade: {e}"))?;
            }
            Err(reason) => {
                writeln!(writer, "Skipped line {line_num}: {reason}")
                    .map_err(|e| format!("failed to write warning: {e}"))?;
            }
        }
    }

    if count == 0 {
        writeln!(writer, "Summary: no valid scores entered.")
            .map_err(|e| format!("failed to write summary: {e}"))?;
        return Ok(None);
    }

    let average = (total_points as f64) / (count as f64);
    writeln!(
        writer,
        "Summary: {count} scores, average {average:.1}%, passed {passed}/{count}"
    )
    .map_err(|e| format!("failed to write summary: {e}"))?;

    Ok(Some(GradeSummary {
        count,
        passed,
        average,
    }))
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. `#[cfg(test)] mod tests` keeps UNIT TESTS right beside the code they check
//    and excludes them from normal release/debug binaries.
// 2. Unit tests can call private helpers (`apply_bonus`); INTEGRATION TESTS in
//    `tests/` compile as external crates and verify only the `pub` API.
// 3. DOC TESTS in `///` comments are compiled and executed by `cargo test`,
//    proving your examples stay accurate as the code evolves.
// 4. An ASSERTION (`assert!`, `assert_eq!`, `assert_ne!`) fails a test with a
//    clear diff; add a custom format message when extra context helps debug.
// 5. `#[should_panic(expected = "...")]` checks both that a broken invariant
//    panics and that it panics for the exact reason you intended.
// 6. Functions that accept `impl BufRead` and `impl Write` are tested cleanly
//    with `&b"..."[..]` and `Vec<u8>`, including CRLF, bad input, and EOF.

// `#[cfg(test)]` tells `rustc` to compile this module ONLY during `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;

    // Basic ASSERTION macros: `assert!`, `assert_eq!`, and `assert_ne!`.
    #[test]
    fn letter_grade_boundaries() {
        assert_eq!(letter_grade(100), 'A');
        assert_eq!(letter_grade(90), 'A');
        assert_eq!(letter_grade(89), 'B');
        assert_eq!(letter_grade(80), 'B');
        assert_eq!(letter_grade(79), 'C');
        assert_eq!(letter_grade(70), 'C');
        assert_eq!(letter_grade(69), 'D');
        assert_eq!(letter_grade(60), 'D');
        assert_eq!(letter_grade(59), 'F');
        assert_eq!(letter_grade(0), 'F');
        assert_ne!(letter_grade(60), 'F');
    }

    // Custom assertion messages use the same format syntax as `println!`.
    #[test]
    fn private_bonus_helper_caps_at_100() {
        let boosted = apply_bonus(95, 10);
        assert!(
            boosted <= 100,
            "apply_bonus(95, 10) must never exceed 100, got {boosted}"
        );
        assert_eq!(boosted, 100);
        assert_eq!(apply_bonus(250, 50), 100);
        assert_eq!(apply_bonus(72, 5), 77);
    }

    // Tests can return `Result<(), E>` so you can use `?` instead of `.unwrap()`.
    #[test]
    fn parse_valid_score_with_result_return() -> Result<(), String> {
        let entry = parse_score_line("  Grace : 88  ")?;
        assert_eq!(entry.name, "Grace");
        assert_eq!(entry.score, 88);
        Ok(())
    }

    #[test]
    fn parse_rejects_malformed_lines() {
        assert_eq!(
            parse_score_line("no colon"),
            Err(String::from("expected 'Name: score'"))
        );
        assert_eq!(
            parse_score_line("   : 90"),
            Err(String::from("name cannot be empty"))
        );
        assert_eq!(
            parse_score_line("Ada: ninety"),
            Err(String::from("invalid score 'ninety'"))
        );
        assert_eq!(
            parse_score_line("Ada: 101"),
            Err(String::from("score 101 must be between 0 and 100"))
        );
        assert_eq!(
            parse_score_line("Ada: -5"),
            Err(String::from("score -5 must be between 0 and 100"))
        );
    }

    // `#[should_panic(expected = "...")]` passes ONLY if the test panics AND
    // the panic message contains the expected substring.
    #[test]
    #[should_panic(expected = "total must be greater than zero")]
    fn pass_rate_panics_on_zero_total() {
        let _ = pass_rate_percent(0, 0);
    }

    #[test]
    #[should_panic(expected = "cannot exceed total")]
    fn pass_rate_panics_when_passed_exceeds_total() {
        let _ = pass_rate_percent(5, 4);
    }

    #[test]
    fn pass_rate_normal_cases() {
        assert_eq!(pass_rate_percent(0, 5), 0);
        assert_eq!(pass_rate_percent(3, 4), 75);
        assert_eq!(pass_rate_percent(4, 4), 100);
    }

    // Testing `impl BufRead` + `impl Write` directly in memory: `&[u8]`
    // implements `BufRead` and `Vec<u8>` implements `Write`.
    #[test]
    fn summarize_scores_from_in_memory_buffer() {
        let mut input: &[u8] = b"Ada: 100\nGrace: 80\n";
        let mut out = Vec::new();
        let summary = summarize_scores(&mut input, &mut out)
            .expect("in-memory I/O never fails")
            .expect("two valid scores produce a summary");

        assert_eq!(summary.count, 2);
        assert_eq!(summary.passed, 2);
        assert!((summary.average - 90.0).abs() < 1e-9);

        let text = String::from_utf8(out).expect("output is UTF-8");
        assert!(text.contains("Ada: 100 (A)"));
        assert!(text.contains("Summary: 2 scores, average 90.0%, passed 2/2"));
    }
}
