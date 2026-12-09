//! # Exercise 1: Fan-In Word Counts with `mpsc`
//!
//! Write `count_words_parallel(documents: Vec<String>) -> Vec<(usize, usize)>`:
//! - Spawn one thread per document, sending `(doc_index, word_count)` over a
//!   cloned `std::sync::mpsc::Sender` (count words with `split_whitespace().count()`).
//! - Drop the original `Sender` so the channel closes when all threads finish.
//! - Collect every result (using `recv_timeout` so a bug never hangs) and sort
//!   the returned vector by `doc_index`.

#[must_use]
pub fn count_words_parallel(documents: Vec<String>) -> Vec<(usize, usize)> {
    let _ = documents;
    todo!()
}
