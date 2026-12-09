//! Integration tests for Lesson 39 (`l39-testing`).
//!
//! Cargo compiles every `.rs` file in `tests/` as a separate external crate
//! that depends on your library crate. Notice that we import `l39_testing`
//! by crate name (hyphens in package names become underscores in Rust) and
//! can only access `pub` items -- private helpers like `apply_bonus` are
//! inaccessible here.

use l39_testing::{letter_grade, parse_score_line, pass_rate_percent, summarize_scores};

#[test]
fn public_api_end_to_end_session() -> Result<(), String> {
    // Mixed valid lines, CRLF Windows line endings, and invalid lines.
    let mut input: &[u8] = b"Ada: 92\r\nbad line\r\nLinus: 55\r\nGrace: 85\r\n";
    let mut out = Vec::new();

    let summary = summarize_scores(&mut input, &mut out)?
        .ok_or_else(|| String::from("expected a summary for three valid scores"))?;

    assert_eq!(summary.count, 3);
    assert_eq!(summary.passed, 2);
    assert_eq!(pass_rate_percent(summary.passed, summary.count), 66);

    let output = String::from_utf8(out).map_err(|e| e.to_string())?;
    assert!(output.contains("Ada: 92 (A)"));
    assert!(output.contains("Skipped line 2: expected 'Name: score'"));
    assert!(output.contains("Linus: 55 (F)"));
    assert!(output.contains("Grace: 85 (B)"));
    assert!(output.contains("passed 2/3"));
    Ok(())
}

#[test]
fn empty_stream_returns_none_without_panicking() -> Result<(), String> {
    let mut input: &[u8] = b"";
    let mut out = Vec::new();
    let summary = summarize_scores(&mut input, &mut out)?;
    assert_eq!(summary, None);

    let output = String::from_utf8(out).map_err(|e| e.to_string())?;
    assert!(output.contains("Summary: no valid scores entered."));
    Ok(())
}

#[test]
fn blank_line_stops_reading_early() -> Result<(), String> {
    let mut input: &[u8] = b"Ada: 75\r\n\r\nIgnored: 100\r\n";
    let mut out = Vec::new();
    let summary = summarize_scores(&mut input, &mut out)?
        .ok_or_else(|| String::from("expected summary for one score"))?;

    assert_eq!(summary.count, 1);
    assert_eq!(letter_grade(75), 'C');
    let output = String::from_utf8(out).map_err(|e| e.to_string())?;
    assert!(!output.contains("Ignored"));
    Ok(())
}

#[test]
fn parse_and_grade_pipeline() -> Result<(), String> {
    let entry = parse_score_line("Katherine: 99")?;
    assert_eq!(letter_grade(entry.score), 'A');
    Ok(())
}
