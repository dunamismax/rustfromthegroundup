//! # Lesson 53: Chat Server (Part 6 Project)
//!
//! Part 6: Fearless Concurrency. First published 2026-12-09.
//!
//! Combine `tokio::net`, `tokio::sync::broadcast`, `tokio::sync::watch`,
//! `Arc<Mutex<_>>`, and `tokio::select!` into a real multi-client async TCP
//! chat server with nicknames, `/who`, `/quit`, room broadcasts, graceful
//! shutdown, and a deterministic multi-client integration test.
//!
//! Run the self-contained demo with: `cargo run -p l53-chat-server`
//! Or run a live server with: `cargo run -p l53-chat-server -- --serve 127.0.0.1:7000`

pub mod protocol;
pub mod server;

// --- LESSON START ---

use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::server::ChatServer;

const IO_TIMEOUT: Duration = Duration::from_secs(5);

/// A small framed-line TCP client used by both the built-in demo and the
/// integration tests. Every read and write is guarded by `IO_TIMEOUT` so a
/// broken server or test never hangs.
pub struct ChatClient {
    reader: BufReader<tokio::net::tcp::OwnedReadHalf>,
    writer: tokio::net::tcp::OwnedWriteHalf,
}

impl ChatClient {
    pub async fn connect(addr: SocketAddr) -> io::Result<Self> {
        let stream = timeout(IO_TIMEOUT, TcpStream::connect(addr))
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "connect timed out"))??;
        let (read_half, write_half) = stream.into_split();
        Ok(Self {
            reader: BufReader::new(read_half),
            writer: write_half,
        })
    }

    pub async fn send_line(&mut self, line: &str) -> io::Result<()> {
        let frame = format!("{line}\n");
        timeout(IO_TIMEOUT, async {
            self.writer.write_all(frame.as_bytes()).await?;
            self.writer.flush().await
        })
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "write timed out"))?
    }

    pub async fn next_line(&mut self) -> io::Result<String> {
        let mut buf = String::new();
        let n = timeout(IO_TIMEOUT, self.reader.read_line(&mut buf))
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "read timed out"))??;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "server closed connection",
            ));
        }
        Ok(buf.trim_end_matches(['\r', '\n']).to_string())
    }
}

/// Runs a deterministic two-client demo against an ephemeral local server so
/// learners can run `cargo run -p l53-chat-server` and watch the full protocol
/// in action without opening three terminals first.
pub async fn run_demo_session() -> io::Result<Vec<String>> {
    let server = ChatServer::start("127.0.0.1:0").await?;
    let addr = server.addr();
    let mut transcript = Vec::new();

    let mut ada = ChatClient::connect(addr).await?;
    let ada_welcome = ada.next_line().await?;
    transcript.push(format!("ada welcome: {ada_welcome}"));

    let mut bob = ChatClient::connect(addr).await?;
    let bob_welcome = bob.next_line().await?;
    transcript.push(format!("bob welcome: {bob_welcome}"));
    // Ada observes Bob's join notification.
    let _ada_saw_bob_join = ada.next_line().await?;

    ada.send_line("/nick ada").await?;
    transcript.push(format!("ada rename: {}", ada.next_line().await?));
    transcript.push(format!("bob saw rename: {}", bob.next_line().await?));

    bob.send_line("/nick bob").await?;
    transcript.push(format!("bob rename: {}", bob.next_line().await?));
    let _ada_saw_bob_rename = ada.next_line().await?;

    ada.send_line("/who").await?;
    transcript.push(format!("ada saw who: {}", ada.next_line().await?));

    ada.send_line("Hello from Rust!").await?;
    transcript.push(format!("bob heard: {}", bob.next_line().await?));

    bob.send_line("Async broadcast works!").await?;
    transcript.push(format!("ada heard: {}", ada.next_line().await?));

    bob.send_line("/quit").await?;
    let _bob_bye = bob.next_line().await?;
    drop(bob);
    transcript.push(format!("ada saw leave: {}", ada.next_line().await?));

    drop(ada);
    server.shutdown().await?;
    transcript.push("Chat server shut down cleanly.".to_string());
    Ok(transcript)
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. `tokio::sync::broadcast` delivers every room event to all subscribed
//    client tasks without blocking the sender; subscribe BEFORE emitting the
//    join event so no messages fall through a race window.
// 2. Separating protocol parsing (`protocol.rs`), server state (`server.rs`),
//    and the CLI entry point (`main.rs`) keeps each layer small and testable.
// 3. Deterministic concurrency tests synchronize on protocol replies (`* welcome`,
//    `* nick changed to ...`, `* ... left`) with strict timeouts instead of
//    fragile `sleep` calls.
// 4. `into_split()` gives owned read and write halves (`OwnedReadHalf`,
//    `OwnedWriteHalf`) that can live inside structs or move across tasks.
