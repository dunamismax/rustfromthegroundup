//! Persistent key-value storage engine backed by an append-only log.
//!
//! Reads (`get`) hit an in-memory `BTreeMap` index in `O(log N)` time with zero
//! disk I/O. Writes (`set`, `del`) append one checksummed frame to the log file
//! first, then update the in-memory index. Over time, overwrites and tombstones
//! accumulate stale bytes on disk; `compact` writes a fresh log containing only
//! the currently live keys and atomically swaps it into place.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::log::{Record, StoreError, encode_record, replay_bytes, validate_key};

/// Controls whether each write calls `File::sync_data` (`fsync`) immediately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    /// Flush and call `sync_data()` on every write (safest across power loss).
    Fsync,
    /// Flush into the OS page cache without calling `sync_data()` on every write
    /// (much higher throughput for bulk loads and benchmarks; `compact` still syncs).
    Buffered,
}

/// Snapshot of storage engine size and recovery metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreStats {
    /// Number of currently live keys in the index.
    pub live_keys: usize,
    /// Current size of the append-only log file in bytes.
    pub log_bytes: u64,
    /// Trailing torn bytes truncated away during the most recent `open`.
    pub recovered_truncated_bytes: u64,
}

/// Space-reclamation summary returned by `KvStore::compact`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactionStats {
    /// Log size in bytes before compaction.
    pub before_bytes: u64,
    /// Log size in bytes after compaction.
    pub after_bytes: u64,
    /// Number of live keys written into the compacted log.
    pub live_keys: usize,
}

/// A persistent, crash-recoverable key-value store backed by one append-only file.
pub struct KvStore {
    path: PathBuf,
    /// Kept inside `Option` so `compact` can close the OS file handle before
    /// renaming the replacement file on Windows.
    file: Option<File>,
    index: BTreeMap<String, String>,
    log_bytes: u64,
    recovered_truncated_bytes: u64,
    durability: Durability,
}

impl KvStore {
    /// Opens an existing log file (or creates a new one) using `Durability::Fsync`.
    ///
    /// If the previous process crashed mid-write and left a truncated tail record,
    /// `open` automatically truncates the file back to the last valid record boundary.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        Self::open_with_durability(path, Durability::Fsync)
    }

    /// Opens an existing log file (or creates a new one) with explicit durability.
    pub fn open_with_durability(
        path: impl AsRef<Path>,
        durability: Durability,
    ) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }

        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&path)?;

        let mut raw = Vec::new();
        file.read_to_end(&mut raw)?;

        let replay = replay_bytes(&raw)?;
        let valid_bytes = u64::try_from(replay.valid_bytes).unwrap_or(u64::MAX);
        let recovered_truncated_bytes =
            u64::try_from(replay.truncated_tail_bytes).unwrap_or(u64::MAX);

        if replay.truncated_tail_bytes > 0 {
            // CRASH RECOVERY: discard the incomplete torn write at the tail so
            // future appends land cleanly on a valid record boundary.
            file.set_len(valid_bytes)?;
            file.sync_data()?;
        }
        file.seek(SeekFrom::Start(valid_bytes))?;

        Ok(Self {
            path,
            file: Some(file),
            index: replay.entries,
            log_bytes: valid_bytes,
            recovered_truncated_bytes,
            durability,
        })
    }

    /// Looks up a key in the in-memory index without touching disk.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.index.get(key).map(String::as_str)
    }

    /// Appends a `SET` record to the log, then updates the in-memory index.
    pub fn set(&mut self, key: String, value: String) -> Result<(), StoreError> {
        let record = Record::Set {
            key: key.clone(),
            value: value.clone(),
        };
        let frame = encode_record(&record)?;
        self.append_frame(&frame)?;
        self.index.insert(key, value);
        Ok(())
    }

    /// Appends a `DEL` tombstone if `key` exists and removes it from the index.
    ///
    /// Returns `Ok(true)` if the key existed and was removed, or `Ok(false)` if
    /// the key was already absent (avoiding unnecessary tombstones on disk).
    pub fn del(&mut self, key: &str) -> Result<bool, StoreError> {
        validate_key(key)?;
        if !self.index.contains_key(key) {
            return Ok(false);
        }
        let frame = encode_record(&Record::Del {
            key: key.to_string(),
        })?;
        self.append_frame(&frame)?;
        self.index.remove(key);
        Ok(true)
    }

    /// Rewrites the log with only currently live keys via a sibling temp file,
    /// reclaiming space from overwrites and tombstones.
    pub fn compact(&mut self) -> Result<CompactionStats, StoreError> {
        let before_bytes = self.log_bytes;
        let tmp_path = temp_compaction_path(&self.path);

        let mut tmp_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp_path)?;

        let mut after_bytes = 0u64;
        for (key, value) in &self.index {
            let frame = encode_record(&Record::Set {
                key: key.clone(),
                value: value.clone(),
            })?;
            tmp_file.write_all(&frame)?;
            after_bytes += u64::try_from(frame.len()).unwrap_or(0);
        }
        tmp_file.flush()?;
        tmp_file.sync_data()?;
        drop(tmp_file);

        // Close the active handle before replacing the target path. On Unix an
        // open file can be unlinked/renamed over, but Windows rejects renaming
        // onto a file that still has an open handle in this process.
        drop(self.file.take());

        if let Err(err) = fs::rename(&tmp_path, &self.path) {
            // Reopen the original file so `self` stays usable if rename fails.
            let _ = fs::remove_file(&tmp_path);
            let mut reopened = OpenOptions::new()
                .create(true)
                .read(true)
                .write(true)
                .truncate(false)
                .open(&self.path)?;
            reopened.seek(SeekFrom::End(0))?;
            self.file = Some(reopened);
            return Err(StoreError::Io(err));
        }

        let mut new_file = OpenOptions::new().read(true).write(true).open(&self.path)?;
        new_file.seek(SeekFrom::End(0))?;
        self.file = Some(new_file);
        self.log_bytes = after_bytes;

        Ok(CompactionStats {
            before_bytes,
            after_bytes,
            live_keys: self.index.len(),
        })
    }

    /// Returns current key count, log size, and recovered torn-write bytes.
    #[must_use]
    pub fn stats(&self) -> StoreStats {
        StoreStats {
            live_keys: self.index.len(),
            log_bytes: self.log_bytes,
            recovered_truncated_bytes: self.recovered_truncated_bytes,
        }
    }

    /// Returns all currently live keys in deterministic sorted order.
    #[must_use]
    pub fn keys(&self) -> Vec<String> {
        self.index.keys().cloned().collect()
    }

    fn append_frame(&mut self, frame: &[u8]) -> Result<(), StoreError> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| StoreError::Io(std::io::Error::other("log file handle is closed")))?;
        file.write_all(frame)?;
        file.flush()?;
        if self.durability == Durability::Fsync {
            file.sync_data()?;
        }
        self.log_bytes += u64::try_from(frame.len()).unwrap_or(0);
        Ok(())
    }
}

fn temp_compaction_path(log_path: &Path) -> PathBuf {
    let mut os = log_path.as_os_str().to_os_string();
    os.push(".compact.tmp");
    PathBuf::from(os)
}
