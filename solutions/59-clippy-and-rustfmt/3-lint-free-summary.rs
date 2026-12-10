//! # Exercise 3: Lint-Free Score Summary
//!
//! Implement `format_score_summary(name: &str, scores: &[u32]) -> String` so
//! it passes Clippy with `-D warnings`:
//! - If `scores.is_empty()`, return `"{name}: no scores"`.
//! - Otherwise compute the integer sum and average (`sum / len`), and return
//!   `"{name}: {count} scores (sum={sum}, avg={avg})"`.

#[must_use]
pub fn format_score_summary(name: &str, scores: &[u32]) -> String {
    if scores.is_empty() {
        return format!("{name}: no scores");
    }

    let count = scores.len();
    let sum: u64 = scores.iter().copied().map(u64::from).sum();
    let avg = sum / count as u64;
    format!("{name}: {count} scores (sum={sum}, avg={avg})")
}
