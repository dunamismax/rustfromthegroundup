//! End-to-end integration tests for Lesson 64: Capstone Key-Value Store.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use l64_capstone_key_value_store::log::{Record, StoreError, encode_record};
use l64_capstone_key_value_store::protocol::Response;
use l64_capstone_key_value_store::run_benchmark;
use l64_capstone_key_value_store::server::{KvClient, KvServer};
use l64_capstone_key_value_store::store::KvStore;

struct TestLog {
    path: PathBuf,
}

impl TestLog {
    fn new(name: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("rftgu-l64-it-{name}-{pid}-{id}.kvlog"));
        let _ = fs::remove_file(&path);
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestLog {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        let mut tmp = self.path.as_os_str().to_os_string();
        tmp.push(".compact.tmp");
        let _ = fs::remove_file(PathBuf::from(tmp));
    }
}

#[test]
fn crash_recovery_truncates_mid_record_and_reopens_cleanly() {
    let log = TestLog::new("crash-recovery");

    // 1. Write 3 valid records and close the store.
    let valid_len = {
        let mut store = KvStore::open(log.path()).expect("open fresh store");
        store
            .set("a".to_string(), "one".to_string())
            .expect("set a");
        store
            .set("b".to_string(), "two".to_string())
            .expect("set b");
        store
            .set("c".to_string(), "three".to_string())
            .expect("set c");
        store.stats().log_bytes
    };

    // 2. Simulate a mid-record crash by appending half of a 4th record.
    let torn_record = encode_record(&Record::Set {
        key: "interrupted".to_string(),
        value: "half-written-payload".to_string(),
    })
    .expect("encode torn record");
    let cut = torn_record.len() / 2;
    {
        let mut raw = OpenOptions::new()
            .append(true)
            .open(log.path())
            .expect("open log for torn append");
        raw.write_all(&torn_record[..cut]).expect("write half");
        raw.flush().expect("flush half");
    }

    // 3. Reopen: store must truncate the torn tail and preserve all 3 valid keys.
    {
        let mut recovered = KvStore::open(log.path()).expect("recover torn log");
        let stats = recovered.stats();
        assert_eq!(stats.live_keys, 3);
        assert_eq!(stats.log_bytes, valid_len);
        assert_eq!(stats.recovered_truncated_bytes, cut as u64);
        assert_eq!(recovered.get("a"), Some("one"));
        assert_eq!(recovered.get("b"), Some("two"));
        assert_eq!(recovered.get("c"), Some("three"));
        assert_eq!(recovered.get("interrupted"), None);

        // Appending new data after recovery must succeed cleanly.
        recovered
            .set("d".to_string(), "four".to_string())
            .expect("set after recovery");
    }

    // 4. Reopen a second time: zero torn bytes remain and all 4 keys persist.
    let final_store = KvStore::open(log.path()).expect("reopen after post-recovery write");
    assert_eq!(final_store.stats().recovered_truncated_bytes, 0);
    assert_eq!(final_store.stats().live_keys, 4);
    assert_eq!(final_store.get("d"), Some("four"));
}

#[test]
fn corrupted_checksum_in_middle_of_log_is_rejected() {
    let log = TestLog::new("corrupt-crc");
    {
        let mut store = KvStore::open(log.path()).expect("open fresh store");
        store
            .set("first".to_string(), "safe".to_string())
            .expect("set first");
        store
            .set("second".to_string(), "also-safe".to_string())
            .expect("set second");
    }

    // Flip a bit in the payload of the very first record.
    let mut bytes = fs::read(log.path()).expect("read log");
    bytes[14] ^= 0x80;
    fs::write(log.path(), &bytes).expect("write tampered log");

    let err = KvStore::open(log.path());
    assert!(
        matches!(err, Err(StoreError::CorruptRecord { offset: 0, .. })),
        "expected CorruptRecord at offset 0"
    );
}

#[test]
fn compaction_reclaims_stale_records_and_persists_live_keys() {
    let log = TestLog::new("compaction");
    {
        let mut store = KvStore::open(log.path()).expect("open store");
        for round in 0..25 {
            store
                .set("counter".to_string(), format!("round-{round}"))
                .expect("overwrite counter");
        }
        for i in 0..10 {
            let key = format!("temp-{i}");
            store
                .set(key.clone(), "delete-me".to_string())
                .expect("set temp");
            assert!(store.del(&key).expect("del temp"));
        }
        store
            .set("keep".to_string(), "value with spaces".to_string())
            .expect("set keep");

        let stats = store.compact().expect("compact log");
        assert!(
            stats.after_bytes < stats.before_bytes,
            "expected compaction to shrink log: {stats:?}"
        );
        assert_eq!(stats.live_keys, 2);
    }

    let reopened = KvStore::open(log.path()).expect("reopen compacted store");
    assert_eq!(reopened.stats().live_keys, 2);
    assert_eq!(reopened.get("counter"), Some("round-24"));
    assert_eq!(reopened.get("keep"), Some("value with spaces"));
    assert_eq!(reopened.get("temp-0"), None);
}

#[tokio::test]
async fn concurrent_tcp_clients_and_restart_persistence() {
    let log = TestLog::new("concurrent-tcp");
    let store = KvStore::open(log.path()).expect("open store");
    let server = KvServer::bind("127.0.0.1:0", store)
        .await
        .expect("bind server");
    let addr = server.local_addr().to_string();

    // Spawn 8 concurrent clients, each writing 5 keys, reading them back, and deleting 1.
    let mut handles = Vec::new();
    for worker in 0..8 {
        let target = addr.clone();
        handles.push(tokio::spawn(async move {
            let mut client = KvClient::connect(&target).await.expect("connect client");
            assert_eq!(client.ping().await.expect("ping"), Response::Pong);

            for item in 0..5 {
                let key = format!("w{worker}:k{item}");
                let val = format!("worker {worker} item {item}");
                assert_eq!(client.set(&key, &val).await.expect("set"), Response::Ok);
                assert_eq!(client.get(&key).await.expect("get"), Response::Value(val));
            }

            let del_key = format!("w{worker}:k0");
            assert_eq!(client.del(&del_key).await.expect("del"), Response::Deleted);
            assert_eq!(
                client.get(&del_key).await.expect("get after del"),
                Response::NotFound
            );
            assert_eq!(client.quit().await.expect("quit"), Response::Bye);
        }));
    }

    for handle in handles {
        handle.await.expect("client task should succeed");
    }

    // Trigger compaction over TCP and check stats.
    let mut admin = KvClient::connect(&addr).await.expect("connect admin");
    match admin.compact().await.expect("compact over tcp") {
        Response::Compacted {
            before_bytes,
            after_bytes,
            live_keys,
        } => {
            assert_eq!(live_keys, 32);
            assert!(after_bytes < before_bytes);
        }
        other => panic!("expected Compacted response, got {other:?}"),
    }
    assert!(matches!(
        admin.stats().await.expect("stats"),
        Response::Stats { live_keys: 32, .. }
    ));
    let _ = admin.quit().await;

    server.shutdown().await.expect("clean server shutdown");

    // Reopen from disk and confirm all 32 surviving keys match.
    let reopened = KvStore::open(log.path()).expect("reopen persisted log");
    assert_eq!(reopened.stats().live_keys, 32);
    for worker in 0..8 {
        assert_eq!(reopened.get(&format!("w{worker}:k0")), None);
        for item in 1..5 {
            assert_eq!(
                reopened.get(&format!("w{worker}:k{item}")),
                Some(format!("worker {worker} item {item}").as_str())
            );
        }
    }
}

#[tokio::test]
async fn malformed_protocol_lines_return_err_without_dropping_connection() {
    let log = TestLog::new("bad-proto");
    let store = KvStore::open(log.path()).expect("open store");
    let server = KvServer::bind("127.0.0.1:0", store)
        .await
        .expect("bind server");
    let addr = server.local_addr();

    let stream = TcpStream::connect(addr).await.expect("raw connect");
    let (r, mut w) = stream.into_split();
    let mut reader = BufReader::new(r);

    w.write_all(b"BOGUS_CMD\r\n").await.expect("write bogus");
    w.flush().await.expect("flush");
    let mut resp = String::new();
    reader.read_line(&mut resp).await.expect("read err");
    assert!(resp.starts_with("ERR "), "expected ERR line, got {resp:?}");

    // The same connection must stay healthy for the next valid command.
    w.write_all(b"PING\n").await.expect("write ping");
    w.flush().await.expect("flush");
    resp.clear();
    reader.read_line(&mut resp).await.expect("read pong");
    assert_eq!(resp.trim(), "PONG");

    drop(reader);
    drop(w);
    server.shutdown().await.expect("shutdown");
}

#[tokio::test]
async fn client_connect_error_returns_clean_err() {
    let err = KvClient::connect("not-a-valid-host:99999").await;
    assert!(err.is_err());
}

#[test]
fn benchmark_runs_and_reports_compaction_savings() {
    let report = run_benchmark(100).expect("benchmark should succeed");
    assert_eq!(report.ops, 100);
    assert_eq!(report.compaction.live_keys, 25);
    assert!(report.compaction.after_bytes < report.compaction.before_bytes);
    let summary = report.format_summary();
    assert!(summary.contains("SET throughput:"));
    assert!(summary.contains("GET throughput:"));
}
