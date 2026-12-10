//! # Exercise 2: Crash-Safe Log Replay and Compaction
//!
//! Implement `replay_log(lines: &[&str]) -> (BTreeMap<String, String>, usize)`
//! and `compact_records(entries: &BTreeMap<String, String>) -> Vec<String>` for
//! a text write-ahead log where each complete record is either
//! `"SET:<key>:<value>;OK"` or `"DEL:<key>;OK"`:
//! - Any line missing the `";OK"` commit suffix represents a torn write from a
//!   crash: ignore it, count it in the returned `truncated_count` (second tuple
//!   element), and stop replaying.
//! - `compact_records` emits one `"SET:<key>:<value>;OK"` line per live entry
//!   in sorted key order so replaying the compacted lines reproduces the exact
//!   same map.

use std::collections::BTreeMap;

pub fn replay_log(_lines: &[&str]) -> (BTreeMap<String, String>, usize) {
    todo!("replay complete ;OK records and stop at the first torn tail")
}

pub fn compact_records(_entries: &BTreeMap<String, String>) -> Vec<String> {
    todo!("emit one SET:<key>:<value>;OK line per live entry")
}
