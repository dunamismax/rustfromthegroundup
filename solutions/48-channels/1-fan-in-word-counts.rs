//! # Exercise 1: Fan-In Word Counts with `mpsc`
//!
//! Write `count_words_parallel(documents: Vec<String>) -> Vec<(usize, usize)>`:
//! - Spawn one thread per document, sending `(doc_index, word_count)` over a
//!   cloned `std::sync::mpsc::Sender` (count words with `split_whitespace().count()`).
//! - Drop the original `Sender` so the channel closes when all threads finish.
//! - Collect every result (using `recv_timeout` so a bug never hangs) and sort
//!   the returned vector by `doc_index`.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[must_use]
pub fn count_words_parallel(documents: Vec<String>) -> Vec<(usize, usize)> {
    if documents.is_empty() {
        return Vec::new();
    }

    let total_docs = documents.len();
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::with_capacity(total_docs);

    for (idx, doc) in documents.into_iter().enumerate() {
        let worker_tx = tx.clone();
        handles.push(thread::spawn(move || {
            let count = doc.split_whitespace().count();
            worker_tx
                .send((idx, count))
                .expect("receiver stays alive until all threads finish");
        }));
    }

    // Drop the unused original sender so the channel disconnects once every
    // spawned worker finishes.
    drop(tx);

    let timeout = Duration::from_secs(5);
    let mut results = Vec::with_capacity(total_docs);
    loop {
        match rx.recv_timeout(timeout) {
            Ok(pair) => results.push(pair),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out waiting for word count workers");
            }
        }
    }

    for handle in handles {
        handle.join().expect("word-count worker should not panic");
    }

    results.sort_by_key(|(idx, _)| *idx);
    results
}
