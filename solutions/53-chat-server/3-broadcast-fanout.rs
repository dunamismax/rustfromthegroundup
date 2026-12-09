//! # Exercise 3: Broadcast Channel Fan-Out
//!
//! Write `pub async fn fanout_messages(subscribers: usize, messages: &[&str]) -> Vec<Vec<String>>`:
//! - Return an empty vector when `subscribers == 0`.
//! - Create a `tokio::sync::broadcast::channel` with capacity at least
//!   `messages.len().max(1)`.
//! - Subscribe all `subscribers` receivers BEFORE sending any messages, spawn
//!   one task per receiver to collect every message until `Closed`, then send
//!   each message, drop the sender, and await all subscriber tasks in order.

use tokio::sync::broadcast;

pub async fn fanout_messages(subscribers: usize, messages: &[&str]) -> Vec<Vec<String>> {
    if subscribers == 0 {
        return Vec::new();
    }

    let capacity = messages.len().max(1);
    let (tx, _initial_rx) = broadcast::channel::<String>(capacity);

    // Subscribe every receiver BEFORE sending so no subscriber misses an event.
    let mut handles = Vec::with_capacity(subscribers);
    for _ in 0..subscribers {
        let mut rx = tx.subscribe();
        handles.push(tokio::spawn(async move {
            let mut received = Vec::new();
            loop {
                match rx.recv().await {
                    Ok(msg) => received.push(msg),
                    Err(broadcast::error::RecvError::Closed) => break,
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                }
            }
            received
        }));
    }

    for &msg in messages {
        let _ = tx.send(msg.to_string());
    }
    // Dropping `tx` closes the broadcast channel so every subscriber sees `Closed`.
    drop(tx);

    let mut transcripts = Vec::with_capacity(subscribers);
    for handle in handles {
        transcripts.push(handle.await.expect("subscriber task should not panic"));
    }
    transcripts
}
