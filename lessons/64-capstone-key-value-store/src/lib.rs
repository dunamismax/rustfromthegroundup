//! # Lesson 64: Capstone: Key-Value Store
//!
//! Part 8: The Toolsmith Path. First published 2026-12-10.
//!
//! This capstone brings the entire course together into one cohesive, tested,
//! fuzzed, and benchmarked systems program: a persistent key-value store with
//! a CRC-32 checksummed append-only log, automatic crash recovery for torn
//! writes, atomic log compaction, a line-based TCP protocol, a concurrent
//! async server (`tokio`), a `clap` CLI client, property tests (`proptest`),
//! a `cargo-fuzz` log-reader target, and an `Instant` + `black_box` benchmark.
//!
//! Run the end-to-end demo with:
//!   `cargo run -p l64-capstone-key-value-store`
//! Run the benchmark in release mode with:
//!   `cargo run --release -p l64-capstone-key-value-store -- bench --ops 5000`
//! Run a live TCP server and talk to it from another terminal:
//!   `cargo run -p l64-capstone-key-value-store -- serve --addr 127.0.0.1:7100 --data kv.log`

// --- LESSON START ---

// Each concern lives in a focused module with a narrow boundary:
// - `log`:      pure binary codec, CRC-32 checksums, replay, and fuzz harness
// - `store`:    on-disk `KvStore` with crash recovery and atomic compaction
// - `protocol`: pure synchronous line-protocol parser and formatter
// - `server`:   concurrent `tokio` TCP server and `KvClient`
pub mod log;
pub mod protocol;
pub mod server;
pub mod store;

use std::fs::{self, OpenOptions};
use std::hint::black_box;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::log::{Record, StoreError, encode_record};
use crate::protocol::Response;
use crate::server::{KvClient, KvServer};
use crate::store::{CompactionStats, Durability, KvStore};

/// Measurements collected by `run_benchmark`.
#[derive(Debug, Clone, Copy)]
pub struct BenchReport {
    /// Number of operations timed for `SET` and `GET`.
    pub ops: usize,
    /// Total elapsed time for `ops` sequential writes (buffered log appends).
    pub set_elapsed: Duration,
    /// Total elapsed time for `ops` in-memory `GET` lookups.
    pub get_elapsed: Duration,
    /// Compaction byte savings after overwriting keys.
    pub compaction: CompactionStats,
}

impl BenchReport {
    /// Formats a human-readable benchmark report (ops/sec and compaction ratio).
    #[must_use]
    pub fn format_summary(&self) -> String {
        let set_secs = self.set_elapsed.as_secs_f64().max(1e-9);
        let get_secs = self.get_elapsed.as_secs_f64().max(1e-9);
        let set_ops_per_sec = (self.ops as f64) / set_secs;
        let get_ops_per_sec = (self.ops as f64) / get_secs;

        format!(
            "Benchmark ({} ops):\n  SET throughput: {:.0} ops/sec ({:?})\n  GET throughput: {:.0} ops/sec ({:?})\n  Compaction:     {} bytes -> {} bytes ({} live keys)",
            self.ops,
            set_ops_per_sec,
            self.set_elapsed,
            get_ops_per_sec,
            self.get_elapsed,
            self.compaction.before_bytes,
            self.compaction.after_bytes,
            self.compaction.live_keys,
        )
    }
}

/// Benchmarks `SET`, `GET`, and `compact` against an isolated temporary log.
///
/// Uses `Durability::Buffered` and `std::hint::black_box` (Lesson 61) so the
/// compiler cannot optimize away reads and timings reflect the Rust engine
/// rather than spinning-disk `fsync` latency.
pub fn run_benchmark(ops: usize) -> Result<BenchReport, StoreError> {
    let ops = ops.max(1);
    let temp = TempLogFile::new("bench");
    let mut store = KvStore::open_with_durability(temp.path(), Durability::Buffered)?;

    // Write across a bounded key space (`ops / 4`, at least 1) so compaction
    // reclaims real overwrite bloat, just like a production workload.
    let key_space = (ops / 4).max(1);
    let keys: Vec<String> = (0..key_space).map(|i| format!("key:{i:05}")).collect();
    let values: Vec<String> = (0..ops).map(|i| format!("payload-value-{i:06}")).collect();

    let set_start = Instant::now();
    for (i, val) in values.iter().enumerate() {
        let key = &keys[i % key_space];
        store.set(black_box(key.clone()), black_box(val.clone()))?;
    }
    let set_elapsed = set_start.elapsed();

    let get_start = Instant::now();
    let mut total_bytes_read = 0usize;
    for i in 0..ops {
        let key = black_box(&keys[i % key_space]);
        if let Some(val) = store.get(key) {
            total_bytes_read += val.len();
        }
    }
    black_box(total_bytes_read);
    let get_elapsed = get_start.elapsed();

    let compaction = store.compact()?;

    Ok(BenchReport {
        ops,
        set_elapsed,
        get_elapsed,
        compaction,
    })
}

/// Runs a complete, self-contained capstone demonstration in a temp directory:
/// append -> crash recovery -> compaction -> concurrent TCP clients -> reopen -> benchmark.
pub async fn run_demo() -> Result<String, String> {
    let temp = TempLogFile::new("demo");
    let mut lines = Vec::new();

    // 1. Append records (including an overwrite and a delete tombstone).
    {
        let mut store = KvStore::open(temp.path()).map_err(|e| e.to_string())?;
        store
            .set("course".to_string(), "Rust From The Ground Up".to_string())
            .map_err(|e| e.to_string())?;
        store
            .set("version".to_string(), "0.9".to_string())
            .map_err(|e| e.to_string())?;
        store
            .set("version".to_string(), "1.0".to_string())
            .map_err(|e| e.to_string())?;
        store
            .set("draft".to_string(), "temporary".to_string())
            .map_err(|e| e.to_string())?;
        store.del("draft").map_err(|e| e.to_string())?;
    }

    // 2. Simulate a power-loss TORN WRITE by appending the first 7 bytes of an
    //    incomplete record, then reopen the store to trigger CRASH RECOVERY.
    let partial_frame = encode_record(&Record::Set {
        key: "interrupted".to_string(),
        value: "never-finished".to_string(),
    })
    .map_err(|e| e.to_string())?;
    {
        let mut raw_file = OpenOptions::new()
            .append(true)
            .open(temp.path())
            .map_err(|e| format!("failed to append torn tail: {e}"))?;
        raw_file
            .write_all(&partial_frame[..7])
            .map_err(|e| format!("failed to write torn tail: {e}"))?;
        raw_file
            .flush()
            .map_err(|e| format!("failed to flush torn tail: {e}"))?;
    }

    let mut store = KvStore::open(temp.path()).map_err(|e| e.to_string())?;
    let recovered = store.stats();
    lines.push(format!(
        "Crash recovery: truncated {} torn tail byte(s), recovered {} live key(s)",
        recovered.recovered_truncated_bytes, recovered.live_keys
    ));

    // 3. Compact away the overwritten `version` and deleted `draft` tombstone.
    let compacted = store.compact().map_err(|e| e.to_string())?;
    lines.push(format!(
        "Compacted log: {} bytes -> {} bytes ({} live keys)",
        compacted.before_bytes, compacted.after_bytes, compacted.live_keys
    ));

    // 4. Serve the recovered store over TCP to 3 concurrent async clients.
    let server = KvServer::bind("127.0.0.1:0", store)
        .await
        .map_err(|e| format!("failed to bind server: {e}"))?;
    let addr = server.local_addr().to_string();

    let mut tasks = Vec::new();
    for worker in 1..=3 {
        let addr_clone = addr.clone();
        tasks.push(tokio::spawn(async move {
            let mut client = KvClient::connect(&addr_clone).await?;
            let key = format!("worker:{worker}");
            let value = format!("completed by client {worker}");
            let set_resp = client.set(&key, &value).await?;
            if set_resp != Response::Ok {
                return Err(format!("unexpected SET response: {set_resp:?}"));
            }
            let get_resp = client.get(&key).await?;
            if get_resp != Response::Value(value) {
                return Err(format!("unexpected GET response: {get_resp:?}"));
            }
            let _ = client.quit().await?;
            Ok::<(), String>(())
        }));
    }

    for handle in tasks {
        handle
            .await
            .map_err(|e| format!("client task failed: {e}"))??;
    }
    lines.push("Concurrent TCP clients: 3 clients verified SET + GET".to_string());

    server
        .shutdown()
        .await
        .map_err(|e| format!("failed to shut down server: {e}"))?;

    // 5. Reopen the log from disk to verify every client write survived shutdown.
    let reopened = KvStore::open(temp.path()).map_err(|e| e.to_string())?;
    lines.push(format!(
        "Reopened store from disk: {} live key(s) persisted",
        reopened.stats().live_keys
    ));

    // 6. Run a quick built-in microbenchmark.
    let report = run_benchmark(200).map_err(|e| e.to_string())?;
    lines.push(report.format_summary());

    Ok(lines.join("\n"))
}

/// RAII temporary file guard so demos and benchmarks never leak temp files.
struct TempLogFile {
    path: PathBuf,
}

impl TempLogFile {
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("rftgu-l64-{tag}-{pid}-{id}.kvlog"));
        let _ = fs::remove_file(&path);
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempLogFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        let mut tmp = self.path.as_os_str().to_os_string();
        tmp.push(".compact.tmp");
        let _ = fs::remove_file(PathBuf::from(tmp));
    }
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. Keep pure codecs (`log`, `protocol`) completely separate from I/O
//    (`store`, `server`). That makes unit tests, `proptest`, and `cargo-fuzz`
//    fast, deterministic, and trivial to wire up.
// 2. Append-only logs turn crash recovery into a simple tail-truncation pass,
//    while per-record CRC-32 checksums catch silent corruption in earlier bytes.
// 3. Atomic compaction writes live keys to a sibling temp file, `sync_data()`s
//    it, closes the active handle (critical on Windows), and renames it into
//    place.
// 4. Bridging synchronous disk I/O with an async `tokio` TCP server via
//    `Arc<Mutex<KvStore>>` + `spawn_blocking` keeps worker threads responsive
//    while guaranteeing serializable writes.
// 5. Real systems code relies on layered verification: unit tests, crash
//    simulation, multi-client integration tests, property tests, libFuzzer,
//    and honest `black_box` benchmarks.
