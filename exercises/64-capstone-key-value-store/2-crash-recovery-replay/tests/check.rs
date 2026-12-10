use x64_2_crash_recovery_replay::{compact_records, replay_log};

#[test]
fn replays_sets_overwrites_deletes_and_recovers_from_torn_tail() {
    let log = [
        "SET:lang:rust;OK",
        "SET:temp:old;OK",
        "SET:lang:rust 2024;OK",
        "DEL:temp;OK",
        "SET:url:https://example.com;OK",
        "SET:interrupted:half-wr",
    ];
    let (entries, truncated) = replay_log(&log);
    assert_eq!(
        truncated, 1,
        "expected 1 truncated tail record to be reported"
    );
    assert_eq!(entries.len(), 2, "expected 2 surviving live keys");
    assert_eq!(entries.get("lang").map(String::as_str), Some("rust 2024"));
    assert_eq!(
        entries.get("url").map(String::as_str),
        Some("https://example.com"),
        "colons inside the value must be preserved via split_once"
    );
    assert!(!entries.contains_key("temp"));
    assert!(!entries.contains_key("interrupted"));
}

#[test]
fn compaction_shrinks_history_and_replays_identically() {
    let log = [
        "SET:b:1;OK",
        "SET:a:first;OK",
        "SET:a:second;OK",
        "SET:gone:yes;OK",
        "DEL:gone;OK",
    ];
    let (entries, truncated) = replay_log(&log);
    assert_eq!(truncated, 0);

    let compacted = compact_records(&entries);
    assert_eq!(
        compacted,
        vec!["SET:a:second;OK".to_string(), "SET:b:1;OK".to_string()],
        "compacted records should be in sorted key order with only live keys"
    );

    let refs: Vec<&str> = compacted.iter().map(String::as_str).collect();
    let (replayed, replayed_truncated) = replay_log(&refs);
    assert_eq!(replayed_truncated, 0);
    assert_eq!(replayed, entries);
}
