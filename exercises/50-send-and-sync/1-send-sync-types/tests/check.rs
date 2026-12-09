use std::sync::Arc;
use std::thread;
use x50_1_send_sync_types::{SharedLog, ThreadSafeCounter};

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn types_are_send_and_sync() {
    assert_send_sync::<ThreadSafeCounter>();
    assert_send_sync::<SharedLog>();
}

#[test]
fn counter_increments_across_threads() {
    let counter = Arc::new(ThreadSafeCounter::new(10));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..25 {
                let _ = shared.increment();
            }
        }));
    }
    for h in handles {
        h.join().expect("counter thread should finish");
    }
    assert_eq!(
        counter.value(),
        110,
        "expected 10 + 4*25 = 110 after concurrent increments"
    );
    assert_eq!(
        counter.increment(),
        111,
        "increment() should return the NEW value after adding 1"
    );
}

#[test]
fn shared_log_collects_entries_from_multiple_threads() {
    let log = SharedLog::new();
    let mut handles = Vec::new();
    for id in 0..4 {
        let cloned = log.clone();
        handles.push(thread::spawn(move || {
            cloned.push(format!("worker-{id}"));
        }));
    }
    for h in handles {
        h.join().expect("log thread should finish");
    }
    let mut entries = log.snapshot();
    entries.sort();
    assert_eq!(
        entries,
        vec!["worker-0", "worker-1", "worker-2", "worker-3"],
        "expected all 4 worker entries in snapshot()"
    );
}
