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

#[must_use]
pub fn replay_log(lines: &[&str]) -> (BTreeMap<String, String>, usize) {
    let mut entries = BTreeMap::new();
    let mut truncated = 0usize;

    for &line in lines {
        let Some(body) = line.strip_suffix(";OK") else {
            // Missing commit trailer means a crash interrupted this write;
            // stop replaying so nothing past the torn tail is applied.
            truncated += 1;
            break;
        };

        if let Some(rest) = body.strip_prefix("SET:") {
            // `split_once(':')` preserves colons inside values like URLs.
            if let Some((key, value)) = rest.split_once(':') {
                entries.insert(key.to_string(), value.to_string());
            }
        } else if let Some(key) = body.strip_prefix("DEL:") {
            entries.remove(key);
        }
    }

    (entries, truncated)
}

#[must_use]
pub fn compact_records(entries: &BTreeMap<String, String>) -> Vec<String> {
    // `BTreeMap` iterates in deterministic sorted key order.
    entries
        .iter()
        .map(|(key, value)| format!("SET:{key}:{value};OK"))
        .collect()
}
