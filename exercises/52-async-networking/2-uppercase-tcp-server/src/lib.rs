//! # Exercise 2: Graceful Uppercase TCP Server
//!
//! Write `pub async fn start_uppercase_server() -> std::io::Result<(SocketAddr, watch::Sender<bool>, JoinHandle<()>)>`:
//! - Bind a `TcpListener` on `"127.0.0.1:0"` and return its `local_addr()`.
//! - Accept connections concurrently inside a spawned server task until `true`
//!   is sent on the `watch` channel (or the sender is dropped).
//! - For each client, read newline-framed lines (stripping `\r` and `\n`),
//!   write back `format!("{}\n", trimmed.to_uppercase())`, and flush.
//! - On shutdown, stop accepting and await all spawned connection tasks.

use std::io;
use std::net::SocketAddr;
use tokio::sync::watch;
use tokio::task::JoinHandle;

pub async fn start_uppercase_server()
-> io::Result<(SocketAddr, watch::Sender<bool>, JoinHandle<()>)> {
    todo!()
}
