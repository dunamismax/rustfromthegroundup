//! # Exercise 3: Broadcast Channel Fan-Out
//!
//! Write `pub async fn fanout_messages(subscribers: usize, messages: &[&str]) -> Vec<Vec<String>>`:
//! - Return an empty vector when `subscribers == 0`.
//! - Create a `tokio::sync::broadcast::channel` with capacity at least
//!   `messages.len().max(1)`.
//! - Subscribe all `subscribers` receivers BEFORE sending any messages, spawn
//!   one task per receiver to collect every message until `Closed`, then send
//!   each message, drop the sender, and await all subscriber tasks in order.

pub async fn fanout_messages(subscribers: usize, messages: &[&str]) -> Vec<Vec<String>> {
    let _ = (subscribers, messages);
    todo!()
}
