//! Append-only binary log codec with IEEE CRC-32 checksums and crash recovery.
//!
//! Every mutation (`SET` or `DEL`) is appended as a self-contained binary frame:
//!
//! ```text
//! +------------+------+-----------+-----------+---------------+-----------------+
//! | crc32 (4B) | op   | key_len   | val_len   | key UTF-8     | value UTF-8     |
//! | u32 LE     | 1B   | u32 LE    | u32 LE    | (key_len B)   | (val_len B)     |
//! +------------+------+-----------+-----------+---------------+-----------------+
//! |<-- checksum covers every byte from `op` through the end of `value` ------->|
//! ```
//!
//! Why this layout?
//! - **APPEND-ONLY LOG**: writes always go to the end of the file, so a crash
//!   mid-write can only leave an incomplete **TORN WRITE** at the tail, never
//!   half-overwriting an older record.
//! - **CHECKSUM** (**CRC-32**): catches flipped bits anywhere in the header or
//!   payload instead of silently returning corrupted data.
//! - **TOMBSTONE**: `DEL` appends a record with `op = 2` and `val_len = 0` so
//!   replay knows the key was removed without rewriting the whole file.

use std::collections::BTreeMap;
use std::io;

use thiserror::Error;

/// Fixed record header size in bytes: `crc32 (4) + op (1) + key_len (4) + val_len (4)`.
pub const HEADER_LEN: usize = 13;

/// Opcode for a `SET key value` record.
pub const OP_SET: u8 = 1;

/// Opcode for a `DEL key` tombstone record.
pub const OP_DEL: u8 = 2;

/// Maximum permitted key length in bytes (prevents OOM on malformed headers).
pub const MAX_KEY_LEN: usize = 4 * 1024;

/// Maximum permitted value length in bytes (prevents OOM on malformed headers).
pub const MAX_VALUE_LEN: usize = 1024 * 1024;

/// Errors produced by the log codec and storage engine.
#[derive(Debug, Error)]
pub enum StoreError {
    /// Key is empty, too long, or contains whitespace/control characters.
    #[error("invalid key: {0}")]
    InvalidKey(String),

    /// Value is too long or contains line breaks that conflict with the TCP protocol.
    #[error("invalid value: {0}")]
    InvalidValue(String),

    /// A complete record failed checksum, opcode, or UTF-8 validation.
    #[error("corrupt log record at byte offset {offset}: {reason}")]
    CorruptRecord { offset: usize, reason: String },

    /// Underlying filesystem error.
    #[error("storage I/O error: {0}")]
    Io(#[from] io::Error),
}

/// One mutation stored in the append-only log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    /// Insert or overwrite `key` with `value`.
    Set { key: String, value: String },
    /// Mark `key` as deleted (a TOMBSTONE record).
    Del { key: String },
}

/// Outcome of decoding one frame starting at `offset` in a byte slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeOutcome {
    /// A valid, checksum-verified record ending at `next_offset`.
    Record { record: Record, next_offset: usize },
    /// Reached EOF mid-record (a TORN WRITE from a crash); bytes before `valid_bytes` are intact.
    TruncatedTail { valid_bytes: usize },
    /// A complete record failed integrity checks (checksum, opcode, length cap, or UTF-8).
    Corrupted { offset: usize, reason: String },
}

/// Summary returned after replaying an entire log buffer from byte 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayResult {
    /// Reconstructed live key-value map.
    pub entries: BTreeMap<String, String>,
    /// Number of leading bytes belonging to complete, valid records.
    pub valid_bytes: usize,
    /// Number of trailing bytes belonging to an incomplete torn write (`0` on clean logs).
    pub truncated_tail_bytes: usize,
    /// Total valid records applied during replay (including overwrites and tombstones).
    pub records_replayed: usize,
}

/// Computes the standard IEEE 802.3 CRC-32 checksum over `bytes` in pure safe Rust.
///
/// Known test vector: `crc32(b"123456789") == 0xCBF4_3926`.
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let lsb_set = (crc & 1) != 0;
            crc >>= 1;
            if lsb_set {
                crc ^= 0xEDB8_8320;
            }
        }
    }
    !crc
}

/// Checks that a key is safe for both the binary log and the line-based TCP protocol.
pub fn validate_key(key: &str) -> Result<(), StoreError> {
    if key.is_empty() {
        return Err(StoreError::InvalidKey("key cannot be empty".to_string()));
    }
    if key.len() > MAX_KEY_LEN {
        return Err(StoreError::InvalidKey(format!(
            "key length {} exceeds maximum {MAX_KEY_LEN}",
            key.len()
        )));
    }
    if key
        .bytes()
        .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
    {
        return Err(StoreError::InvalidKey(
            "key cannot contain whitespace or control characters".to_string(),
        ));
    }
    Ok(())
}

/// Checks that a value fits within size bounds and stays on a single protocol line.
pub fn validate_value(value: &str) -> Result<(), StoreError> {
    if value.len() > MAX_VALUE_LEN {
        return Err(StoreError::InvalidValue(format!(
            "value length {} exceeds maximum {MAX_VALUE_LEN}",
            value.len()
        )));
    }
    if value.contains('\n') || value.contains('\r') {
        return Err(StoreError::InvalidValue(
            "value cannot contain CR or LF line breaks".to_string(),
        ));
    }
    Ok(())
}

/// Encodes a single `Record` into its checksummed binary log frame.
pub fn encode_record(record: &Record) -> Result<Vec<u8>, StoreError> {
    let (op, key_bytes, val_bytes) = match record {
        Record::Set { key, value } => {
            validate_key(key)?;
            validate_value(value)?;
            (OP_SET, key.as_bytes(), value.as_bytes())
        }
        Record::Del { key } => {
            validate_key(key)?;
            (OP_DEL, key.as_bytes(), &[][..])
        }
    };

    let key_len = u32::try_from(key_bytes.len())
        .map_err(|_| StoreError::InvalidKey("key length overflows u32".to_string()))?;
    let val_len = u32::try_from(val_bytes.len())
        .map_err(|_| StoreError::InvalidValue("value length overflows u32".to_string()))?;

    let mut frame = Vec::with_capacity(HEADER_LEN + key_bytes.len() + val_bytes.len());
    // Reserve 4 bytes for the CRC-32; we fill it in once the body is written.
    frame.extend_from_slice(&[0u8; 4]);
    frame.push(op);
    frame.extend_from_slice(&key_len.to_le_bytes());
    frame.extend_from_slice(&val_len.to_le_bytes());
    frame.extend_from_slice(key_bytes);
    frame.extend_from_slice(val_bytes);

    let checksum = crc32(&frame[4..]);
    frame[..4].copy_from_slice(&checksum.to_le_bytes());
    Ok(frame)
}

/// Decodes one record starting at `offset` in `bytes`.
///
/// Never panics on any byte slice or offset, making it safe to expose directly
/// to a coverage-guided fuzzer (`cargo-fuzz`).
#[must_use]
pub fn decode_next(bytes: &[u8], offset: usize) -> DecodeOutcome {
    let Some(remaining) = bytes.get(offset..) else {
        return DecodeOutcome::TruncatedTail {
            valid_bytes: bytes.len(),
        };
    };

    if remaining.len() < HEADER_LEN {
        return DecodeOutcome::TruncatedTail {
            valid_bytes: offset,
        };
    }

    let stored_crc = u32::from_le_bytes([remaining[0], remaining[1], remaining[2], remaining[3]]);
    let op = remaining[4];
    let key_len = u32::from_le_bytes([remaining[5], remaining[6], remaining[7], remaining[8]]);
    let val_len = u32::from_le_bytes([remaining[9], remaining[10], remaining[11], remaining[12]]);

    // Validate opcode and size caps BEFORE computing slice ranges so a corrupt
    // or fuzzed header claiming 4 GiB never causes arithmetic overflow or OOM.
    if op != OP_SET && op != OP_DEL {
        return DecodeOutcome::Corrupted {
            offset,
            reason: format!("unknown record opcode {op}"),
        };
    }

    let Ok(key_len_usize) = usize::try_from(key_len) else {
        return DecodeOutcome::Corrupted {
            offset,
            reason: format!("key length {key_len} exceeds addressable memory"),
        };
    };
    let Ok(val_len_usize) = usize::try_from(val_len) else {
        return DecodeOutcome::Corrupted {
            offset,
            reason: format!("value length {val_len} exceeds addressable memory"),
        };
    };

    if key_len_usize == 0 || key_len_usize > MAX_KEY_LEN {
        return DecodeOutcome::Corrupted {
            offset,
            reason: format!("invalid key length {key_len_usize}"),
        };
    }
    if val_len_usize > MAX_VALUE_LEN {
        return DecodeOutcome::Corrupted {
            offset,
            reason: format!("value length {val_len_usize} exceeds maximum {MAX_VALUE_LEN}"),
        };
    }
    if op == OP_DEL && val_len_usize != 0 {
        return DecodeOutcome::Corrupted {
            offset,
            reason: format!("DEL tombstone must have val_len 0, found {val_len_usize}"),
        };
    }

    let Some(frame_len) = HEADER_LEN
        .checked_add(key_len_usize)
        .and_then(|n| n.checked_add(val_len_usize))
    else {
        return DecodeOutcome::Corrupted {
            offset,
            reason: "record length overflow".to_string(),
        };
    };

    // If the header looks structurally valid but the file ended before all
    // payload bytes arrived, treat it as a torn write at the tail.
    if remaining.len() < frame_len {
        return DecodeOutcome::TruncatedTail {
            valid_bytes: offset,
        };
    }

    let computed_crc = crc32(&remaining[4..frame_len]);
    if computed_crc != stored_crc {
        return DecodeOutcome::Corrupted {
            offset,
            reason: format!(
                "CRC-32 mismatch (stored 0x{stored_crc:08x}, computed 0x{computed_crc:08x})"
            ),
        };
    }

    let key_start = HEADER_LEN;
    let key_end = key_start + key_len_usize;
    let val_end = key_end + val_len_usize;

    let Ok(key_str) = std::str::from_utf8(&remaining[key_start..key_end]) else {
        return DecodeOutcome::Corrupted {
            offset,
            reason: "key is not valid UTF-8".to_string(),
        };
    };
    if let Err(err) = validate_key(key_str) {
        return DecodeOutcome::Corrupted {
            offset,
            reason: err.to_string(),
        };
    }

    let record = if op == OP_SET {
        let Ok(val_str) = std::str::from_utf8(&remaining[key_end..val_end]) else {
            return DecodeOutcome::Corrupted {
                offset,
                reason: "value is not valid UTF-8".to_string(),
            };
        };
        if let Err(err) = validate_value(val_str) {
            return DecodeOutcome::Corrupted {
                offset,
                reason: err.to_string(),
            };
        }
        Record::Set {
            key: key_str.to_string(),
            value: val_str.to_string(),
        }
    } else {
        Record::Del {
            key: key_str.to_string(),
        }
    };

    DecodeOutcome::Record {
        record,
        next_offset: offset + frame_len,
    }
}

/// Replays every complete record in `bytes` from offset 0 into a live key-value map.
///
/// - A clean EOF ends replay with `truncated_tail_bytes == 0`.
/// - A torn trailing record ends replay cleanly at the last valid record boundary
///   with `truncated_tail_bytes > 0` so the store can truncate the file on open.
/// - A corrupted complete record (bad checksum, unknown opcode, invalid UTF-8)
///   returns `Err(StoreError::CorruptRecord)` rather than silently discarding data.
pub fn replay_bytes(bytes: &[u8]) -> Result<ReplayResult, StoreError> {
    let mut entries = BTreeMap::new();
    let mut offset = 0usize;
    let mut records_replayed = 0usize;

    while offset < bytes.len() {
        match decode_next(bytes, offset) {
            DecodeOutcome::Record {
                record,
                next_offset,
            } => {
                match record {
                    Record::Set { key, value } => {
                        entries.insert(key, value);
                    }
                    Record::Del { key } => {
                        entries.remove(&key);
                    }
                }
                records_replayed += 1;
                offset = next_offset;
            }
            DecodeOutcome::TruncatedTail { valid_bytes } => {
                return Ok(ReplayResult {
                    entries,
                    valid_bytes,
                    truncated_tail_bytes: bytes.len() - valid_bytes,
                    records_replayed,
                });
            }
            DecodeOutcome::Corrupted { offset, reason } => {
                return Err(StoreError::CorruptRecord { offset, reason });
            }
        }
    }

    Ok(ReplayResult {
        entries,
        valid_bytes: offset,
        truncated_tail_bytes: 0,
        records_replayed,
    })
}

/// Entry point shared by both `fuzz/fuzz_targets/kv_log.rs` (`cargo-fuzz`) and
/// deterministic unit tests.
///
/// Asserts two invariants on arbitrary byte slices:
/// 1. `replay_bytes` never panics on any input.
/// 2. Whenever replay succeeds with live entries, re-encoding those live entries
///    (compaction) and replaying the compacted bytes yields the exact same map.
pub fn fuzz_log_bytes(data: &[u8]) {
    if let Ok(replay) = replay_bytes(data) {
        assert_eq!(replay.valid_bytes + replay.truncated_tail_bytes, data.len());

        let mut compacted = Vec::new();
        for (key, value) in &replay.entries {
            let frame = encode_record(&Record::Set {
                key: key.clone(),
                value: value.clone(),
            })
            .expect("replayed live entries must always re-encode cleanly");
            compacted.extend_from_slice(&frame);
        }

        let replayed = replay_bytes(&compacted)
            .expect("compacted log built from valid entries must replay cleanly");
        assert_eq!(replayed.truncated_tail_bytes, 0);
        assert_eq!(replayed.entries, replay.entries);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn crc32_matches_ieee_standard_test_vector() {
        assert_eq!(crc32(b""), 0x0000_0000);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn encode_and_replay_set_overwrite_and_delete() {
        let mut buf = Vec::new();
        buf.extend_from_slice(
            &encode_record(&Record::Set {
                key: "lang".to_string(),
                value: "rust".to_string(),
            })
            .expect("encode set"),
        );
        buf.extend_from_slice(
            &encode_record(&Record::Set {
                key: "lang".to_string(),
                value: "rust 2024".to_string(),
            })
            .expect("encode overwrite"),
        );
        buf.extend_from_slice(
            &encode_record(&Record::Set {
                key: "temp".to_string(),
                value: "ephemeral".to_string(),
            })
            .expect("encode temp"),
        );
        buf.extend_from_slice(
            &encode_record(&Record::Del {
                key: "temp".to_string(),
            })
            .expect("encode del"),
        );

        let result = replay_bytes(&buf).expect("replay should succeed");
        assert_eq!(result.valid_bytes, buf.len());
        assert_eq!(result.truncated_tail_bytes, 0);
        assert_eq!(result.records_replayed, 4);
        assert_eq!(result.entries.len(), 1);
        assert_eq!(
            result.entries.get("lang").map(String::as_str),
            Some("rust 2024")
        );
    }

    #[test]
    fn truncating_at_every_possible_byte_boundary_recovers_clean_prefix() {
        let rec1 = encode_record(&Record::Set {
            key: "alpha".to_string(),
            value: "one".to_string(),
        })
        .expect("encode rec1");
        let rec2 = encode_record(&Record::Set {
            key: "beta".to_string(),
            value: "two three".to_string(),
        })
        .expect("encode rec2");
        let rec3 = encode_record(&Record::Del {
            key: "alpha".to_string(),
        })
        .expect("encode rec3");

        let mut full = Vec::new();
        full.extend_from_slice(&rec1);
        let end1 = full.len();
        full.extend_from_slice(&rec2);
        let end2 = full.len();
        full.extend_from_slice(&rec3);
        let end3 = full.len();

        for cut in 0..=end3 {
            let replay = replay_bytes(&full[..cut]).expect("truncation must recover cleanly");
            if cut < end1 {
                assert_eq!(replay.valid_bytes, 0);
                assert_eq!(replay.truncated_tail_bytes, cut);
                assert!(replay.entries.is_empty());
            } else if cut < end2 {
                assert_eq!(replay.valid_bytes, end1);
                assert_eq!(replay.truncated_tail_bytes, cut - end1);
                assert_eq!(replay.entries.get("alpha").map(String::as_str), Some("one"));
                assert!(!replay.entries.contains_key("beta"));
            } else if cut < end3 {
                assert_eq!(replay.valid_bytes, end2);
                assert_eq!(replay.truncated_tail_bytes, cut - end2);
                assert_eq!(replay.entries.len(), 2);
            } else {
                assert_eq!(replay.valid_bytes, end3);
                assert_eq!(replay.truncated_tail_bytes, 0);
                assert!(!replay.entries.contains_key("alpha"));
                assert_eq!(
                    replay.entries.get("beta").map(String::as_str),
                    Some("two three")
                );
            }
        }
    }

    #[test]
    fn flipping_any_byte_in_complete_record_triggers_corruption_error() {
        let frame = encode_record(&Record::Set {
            key: "user:42".to_string(),
            value: "ada lovelace".to_string(),
        })
        .expect("encode record");

        for i in 0..frame.len() {
            let mut tampered = frame.clone();
            tampered[i] ^= 0x01;
            let err = replay_bytes(&tampered);
            // Flipping length bytes could make the declared frame longer than
            // `tampered.len()` (which looks like a truncated tail) or exceed
            // MAX_KEY_LEN/MAX_VALUE_LEN; flipping CRC, op, key, or value bytes
            // must always return CorruptRecord.
            if !(5..HEADER_LEN).contains(&i) {
                assert!(
                    matches!(err, Err(StoreError::CorruptRecord { offset: 0, .. })),
                    "expected CorruptRecord when flipping byte {i}, got {err:?}"
                );
            }
        }
    }

    #[test]
    fn fuzz_harness_handles_malicious_and_regression_inputs_without_panic() {
        let cases: &[&[u8]] = &[
            b"",
            &[0u8; 4],
            &[0xFFu8; 13],
            // Valid opcode (SET), huge u32::MAX lengths
            &[0, 0, 0, 0, OP_SET, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0],
            &[0, 0, 0, 0, OP_SET, 1, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF],
            // DEL with non-zero val_len
            &[0, 0, 0, 0, OP_DEL, 1, 0, 0, 0, 1, 0, 0, 0, b'a', b'b'],
            // Invalid UTF-8 key with valid CRC would still be caught after CRC check
            &[
                0x00, 0x00, 0x00, 0x00, OP_SET, 2, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFE,
            ],
        ];
        for case in cases {
            fuzz_log_bytes(case);
        }
    }

    fn key_strategy() -> impl Strategy<Value = String> {
        "[a-zA-Z0-9_.:-]{1,16}"
    }

    fn value_strategy() -> impl Strategy<Value = String> {
        "[a-zA-Z0-9 _.,:;!?/-]{0,32}"
    }

    fn record_strategy() -> impl Strategy<Value = Record> {
        prop_oneof![
            (key_strategy(), value_strategy()).prop_map(|(key, value)| Record::Set { key, value }),
            key_strategy().prop_map(|key| Record::Del { key }),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 128,
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn prop_arbitrary_bytes_never_panic(data in prop::collection::vec(any::<u8>(), 0..256)) {
            fuzz_log_bytes(&data);
        }

        #[test]
        fn prop_record_sequence_roundtrips_and_recovers_from_any_truncation(
            records in prop::collection::vec(record_strategy(), 1..20),
            cut_ratio in 0usize..=100,
        ) {
            let mut log_bytes = Vec::new();
            let mut expected_full = BTreeMap::new();
            let mut boundaries = Vec::new();

            for record in &records {
                let frame = encode_record(record).expect("generated record must encode");
                log_bytes.extend_from_slice(&frame);
                match record {
                    Record::Set { key, value } => {
                        expected_full.insert(key.clone(), value.clone());
                    }
                    Record::Del { key } => {
                        expected_full.remove(key);
                    }
                }
                boundaries.push((log_bytes.len(), expected_full.clone()));
            }

            let full_replay = replay_bytes(&log_bytes).expect("valid log must replay");
            prop_assert_eq!(full_replay.truncated_tail_bytes, 0);
            prop_assert_eq!(full_replay.entries, expected_full);

            let cut = (log_bytes.len() * cut_ratio) / 100;
            let partial = replay_bytes(&log_bytes[..cut]).expect("truncated log must recover");
            let expected_prefix = boundaries
                .iter()
                .rev()
                .find(|(end, _)| *end <= cut)
                .map(|(_, map)| map.clone())
                .unwrap_or_default();
            prop_assert_eq!(partial.entries, expected_prefix);
        }
    }
}
