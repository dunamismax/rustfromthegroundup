//! # Lesson 48: Channels
//!
//! Part 6: Fearless Concurrency. First published 2026-12-09.
//!
//! Learn how threads communicate safely by passing owned values through
//! `std::sync::mpsc` channels, cloning senders for multiple producers, using
//! bounded `sync_channel` queues for backpressure, and building a clean
//! fixed-size worker pool.
//!
//! Run it with: `cargo run -p l48-channels`

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

// --- LESSON START ---

const RECV_TIMEOUT: Duration = Duration::from_secs(5);

// A CHANNEL is a one-way pipe connecting threads: you put values in the
// `Sender<T>` end and pull them out of the `Receiver<T>` end.
//
// `std::sync::mpsc` stands for MPSC -- "Multiple Producer, Single Consumer".
// You can `.clone()` the `Sender<T>` as many times as you like so many
// threads can send messages into the same queue, while one `Receiver<T>` owns
// the reading end.
//
// Sending a value through a channel MOVES ownership of that value to the
// receiving thread. Once `tx.send(parcel)` succeeds, the sender thread can no
// longer touch `parcel`, making data races impossible by construction.
fn single_producer_message(parcel: String) -> String {
    let (tx, rx) = mpsc::channel();

    let handle = thread::spawn(move || {
        tx.send(parcel)
            .expect("receiver stays alive until after recv_timeout");
    });

    // Using `recv_timeout` ensures a test or tool never hangs forever if a
    // bug keeps a sender alive unexpectedly.
    let received = rx
        .recv_timeout(RECV_TIMEOUT)
        .expect("producer thread should deliver its message within timeout");
    handle.join().expect("producer thread should not panic");
    received
}

// Many producers, one consumer: clone `tx` once per worker thread, then DROP
// the original `tx` in the parent thread!
//
// Why drop the original `tx`? A channel only closes when EVERY `Sender` has
// been dropped. If you forget to drop the unused original `tx` before calling
// `for msg in rx` (or looping on `recv_timeout`), the receiver waits forever
// because it believes another message could still arrive.
fn fan_in_many_producers(batches: &[&[i64]]) -> Vec<(usize, i64)> {
    let (tx, rx) = mpsc::channel();

    thread::scope(|scope| {
        for (producer_id, batch) in batches.iter().enumerate() {
            let worker_tx = tx.clone();
            scope.spawn(move || {
                let sum: i64 = batch.iter().sum();
                worker_tx
                    .send((producer_id, sum))
                    .expect("receiver is alive for the entire scope");
            });
        }

        // Drop the parent's copy of `tx` so the channel closes as soon as all
        // scoped producers finish and drop their `worker_tx` clones.
        drop(tx);

        let mut results = Vec::with_capacity(batches.len());
        loop {
            match rx.recv_timeout(RECV_TIMEOUT) {
                Ok(item) => results.push(item),
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    panic!("timed out waiting for producer threads");
                }
            }
        }
        // Thread scheduling order varies from run to run, so sort by
        // `producer_id` to produce deterministic output.
        results.sort_by_key(|(id, _)| *id);
        results
    })
}

// `mpsc::channel()` has an unbounded buffer: a fast producer can queue
// millions of messages if the consumer falls behind.
//
// A BOUNDED CHANNEL (`mpsc::sync_channel(bound)`) holds at most `bound`
// messages in memory. When the buffer is full, `tx.send(...)` blocks the
// producer until the consumer reads an item -- applying natural backpressure.
fn bounded_pipeline(items: &[i64], bound: usize) -> Vec<i64> {
    let capacity = bound.max(1);
    let (tx, rx) = mpsc::sync_channel(capacity);
    let owned_items = items.to_vec();

    let producer = thread::spawn(move || {
        for value in owned_items {
            tx.send(value * 10)
                .expect("consumer drains all items before dropping rx");
        }
    });

    let mut collected = Vec::with_capacity(items.len());
    loop {
        match rx.recv_timeout(RECV_TIMEOUT) {
            Ok(value) => collected.push(value),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out waiting on bounded channel");
            }
        }
    }

    producer.join().expect("bounded producer should not panic");
    collected
}

// A WORKER POOL keeps a fixed number of OS threads alive instead of spawning a
// brand-new thread for every small job.
//
// Here we give each worker its own job inbox (`mpsc::Receiver<Job>`) and a
// cloned `result_tx` pointing at one shared result channel. The dispatcher
// hands out jobs round-robin, drops every job sender to signal shutdown, and
// collects all results. (In Lesson 49 you will also see how `Arc<Mutex<...>>`
// lets multiple workers pull from one shared queue.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Job {
    id: usize,
    value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct JobResult {
    id: usize,
    output: i64,
}

fn run_worker_pool(inputs: &[i64], worker_count: usize) -> Vec<JobResult> {
    if inputs.is_empty() {
        return Vec::new();
    }

    let workers = worker_count.clamp(1, inputs.len());
    let (result_tx, result_rx) = mpsc::channel::<JobResult>();
    let mut job_senders = Vec::with_capacity(workers);
    let mut handles = Vec::with_capacity(workers);

    for _ in 0..workers {
        let (job_tx, job_rx) = mpsc::channel::<Job>();
        let worker_result_tx = result_tx.clone();
        let handle = thread::spawn(move || {
            // Looping directly over `job_rx` exits cleanly as soon as the
            // matching `job_tx` is dropped.
            for job in job_rx {
                let result = JobResult {
                    id: job.id,
                    output: job.value * job.value,
                };
                if worker_result_tx.send(result).is_err() {
                    break;
                }
            }
        });
        job_senders.push(job_tx);
        handles.push(handle);
    }

    // Drop the dispatcher's copy of `result_tx` so `result_rx` disconnects once
    // every worker finishes.
    drop(result_tx);

    // Dispatch all jobs round-robin across workers.
    for (id, &value) in inputs.iter().enumerate() {
        let worker_idx = id % workers;
        job_senders[worker_idx]
            .send(Job { id, value })
            .expect("worker thread should stay alive until job_senders drop");
    }

    // Dropping all `job_senders` closes every worker's inbox so workers exit
    // cleanly after finishing their queued jobs.
    drop(job_senders);

    let mut results = Vec::with_capacity(inputs.len());
    loop {
        match result_rx.recv_timeout(RECV_TIMEOUT) {
            Ok(item) => results.push(item),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out collecting worker pool results");
            }
        }
    }

    for handle in handles {
        handle.join().expect("worker pool thread should not panic");
    }

    results.sort_by_key(|r| r.id);
    results
}

// Channels also detect disconnection in the opposite direction: if the
// `Receiver` has already been dropped, `tx.send(...)` returns `Err(SendError)`
// carrying back the unsent value so the sender can shut down cleanly.
fn send_to_closed_receiver(message: &str) -> bool {
    let (tx, rx) = mpsc::channel::<String>();
    drop(rx);
    tx.send(message.to_string()).is_err()
}

fn main() {
    let delivered = single_producer_message(String::from("parcel-42"));
    println!("Single producer delivered: {delivered}");

    let b0 = [1_i64, 2, 3];
    let b1 = [4_i64, 5, 6];
    let b2 = [7_i64, 8, 9];
    let fan_in = fan_in_many_producers(&[&b0, &b1, &b2]);
    println!("Fan-in sums by producer: {fan_in:?}");

    let bounded = bounded_pipeline(&[1, 2, 3, 4, 5], 2);
    println!("Bounded channel output: {bounded:?}");

    let pool_results = run_worker_pool(&[1, 2, 3, 4, 5, 6], 3);
    let pairs: Vec<(usize, i64)> = pool_results.iter().map(|r| (r.id, r.output)).collect();
    println!("Worker pool results: {pairs:?}");

    let closed_err = send_to_closed_receiver("nobody listening");
    println!("Send after receiver dropped returned Err: {closed_err}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. `std::sync::mpsc::channel()` creates a multiple-producer, single-consumer
//    channel; `tx.send(value)` transfers ownership of `value` across threads.
// 2. Always drop unused `Sender` clones (especially the original `tx` in a
//    fan-in pattern) so the receiver sees `Disconnected` when all producers
//    finish.
// 3. `mpsc::sync_channel(bound)` caps buffered messages in memory and applies
//    backpressure when producers outpace the consumer.
// 4. A fixed-size worker pool avoids spawning a thread per task and shuts down
//    gracefully when its job senders are dropped.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_producer_transfers_owned_string() {
        assert_eq!(
            single_producer_message(String::from("hello-channel")),
            "hello-channel"
        );
    }

    #[test]
    fn fan_in_collects_and_orders_all_producers() {
        let a = [10, 20];
        let b = [5];
        let c: [i64; 0] = [];
        let d = [-3, 13];
        assert_eq!(
            fan_in_many_producers(&[&a, &b, &c, &d]),
            vec![(0, 30), (1, 5), (2, 0), (3, 10)]
        );
    }

    #[test]
    fn bounded_pipeline_preserves_order_even_with_bound_one() {
        assert_eq!(bounded_pipeline(&[], 1), Vec::<i64>::new());
        assert_eq!(bounded_pipeline(&[2, 4, 6, 8], 1), vec![20, 40, 60, 80]);
    }

    #[test]
    fn worker_pool_processes_empty_zero_workers_and_many_jobs() {
        assert_eq!(run_worker_pool(&[], 4), Vec::<JobResult>::new());

        let single_worker = run_worker_pool(&[3, 4], 0);
        assert_eq!(
            single_worker,
            vec![
                JobResult { id: 0, output: 9 },
                JobResult { id: 1, output: 16 },
            ]
        );

        let inputs: Vec<i64> = (1..=20).collect();
        let results = run_worker_pool(&inputs, 4);
        let expected: Vec<JobResult> = inputs
            .iter()
            .enumerate()
            .map(|(id, &v)| JobResult { id, output: v * v })
            .collect();
        assert_eq!(results, expected);
    }

    #[test]
    fn sending_after_receiver_drop_returns_err() {
        assert!(send_to_closed_receiver("late"));
    }
}
