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

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextStats {
    pub index: usize,
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

#[must_use]
pub fn analyze_texts_parallel(texts: &[&str], workers: usize) -> Vec<TextStats> {
    if texts.is_empty() {
        return Vec::new();
    }

    let worker_count = workers.clamp(1, texts.len());
    let next_idx = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(texts.len()));

    thread::scope(|scope| {
        for _ in 0..worker_count {
            let cursor = &next_idx;
            let out = &results;
            scope.spawn(move || {
                loop {
                    let index = cursor.fetch_add(1, Ordering::Relaxed);
                    if index >= texts.len() {
                        break;
                    }
                    let text = texts[index];
                    let item = TextStats {
                        index,
                        lines: text.lines().count(),
                        words: text.split_whitespace().count(),
                        bytes: text.len(),
                    };
                    out.lock().expect("results mutex not poisoned").push(item);
                }
            });
        }
    });

    let mut finished = results.into_inner().expect("results mutex not poisoned");
    finished.sort_by_key(|s| s.index);
    finished
}
