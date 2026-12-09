//! # Exercise 2: Work-Stealing Parallel Text Analyzer
//!
//! Write `analyze_texts_parallel(texts: &[&str], workers: usize) -> Vec<TextStats>`:
//! - Return an empty vector when `texts` is empty.
//! - Use `std::thread::scope`, an `AtomicUsize` work-stealing cursor, and a
//!   `Mutex<Vec<TextStats>>` so `workers` (clamped to `1..=texts.len()`) pull
//!   the next unanalyzed text index until all texts are done.
//! - For each text at `index`, compute `lines` (`text.lines().count()`),
//!   `words` (`text.split_whitespace().count()`), and `bytes` (`text.len()`).
//! - Sort the returned vector by `index`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStats {
    pub index: usize,
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

#[must_use]
pub fn analyze_texts_parallel(texts: &[&str], workers: usize) -> Vec<TextStats> {
    let _ = (texts, workers);
    todo!()
}
