//! # Exercise 3: Lint-Free Score Summary
//!
//! Implement `format_score_summary(name: &str, scores: &[u32]) -> String` so
//! it passes Clippy with `-D warnings`:
//! - If `scores.is_empty()`, return `"{name}: no scores"`.
//! - Otherwise compute the integer sum and average (`sum / len`), and return
//!   `"{name}: {count} scores (sum={sum}, avg={avg})"`.

#[must_use]
pub fn format_score_summary(_name: &str, _scores: &[u32]) -> String {
    todo!("format empty or non-empty summary using inline format args and .copied()")
}
