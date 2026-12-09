//! # Lesson 52: Async Networking
//!
//! Part 6: Fearless Concurrency. First published 2026-12-09.
//!
//! Build an asynchronous TCP echo server and client with `tokio::net`,
//! newline-delimited framing via `BufReader`, per-operation deadlines with
//! `tokio::time::timeout`, and coordinated graceful shutdown via
//! `tokio::sync::watch`.
//!
//! Run it with: `cargo run -p l52-async-networking`

use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;

// --- LESSON START ---

const SERVER_READ_TIMEOUT: Duration = Duration::from_secs(5);
const CLIENT_IO_TIMEOUT: Duration = Duration::from_secs(5);

// TCP ("Transmission Control Protocol") delivers a reliable, ordered stream of
// raw bytes -- it has NO built-in message boundaries. A single write of
// `"hello\nworld\n"` might arrive in one read, two reads, or twelve 1-byte
// reads!
//
// Defining where one message ends and the next begins is called FRAMING. Here
// we use newline-delimited framing: wrap the read half of a `TcpStream` in
// `tokio::io::BufReader` and call `read_line(&mut line)` until `\n` (or EOF).
async fn handle_connection(
    mut stream: TcpStream,
    mut shutdown: watch::Receiver<bool>,
    read_timeout: Duration,
) -> io::Result<()> {
    let (read_half, mut write_half) = stream.split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    loop {
        line.clear();
        // Race the next framed line against the server's graceful-shutdown
        // signal so an idle client never blocks shutdown forever.
        let bytes_read = tokio::select! {
            biased;
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    break;
                }
                continue;
            }
            result = timeout(read_timeout, reader.read_line(&mut line)) => {
                match result {
                    Ok(Ok(n)) => n,
                    Ok(Err(err)) => return Err(err),
                    Err(_) => {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "client idle timeout",
                        ));
                    }
                }
            }
        };

        // `Ok(0)` means the client closed its write half cleanly (EOF).
        if bytes_read == 0 {
            break;
        }

        // Trim both `\r` and `\n` so clients on Linux, macOS, and Windows
        // (`\r\n`) all get identical responses.
        let trimmed = line.trim_end_matches(['\r', '\n']);
        let reply = format!("echo: {trimmed}\n");
        write_half.write_all(reply.as_bytes()).await?;
        write_half.flush().await?;
    }

    Ok(())
}

// Binding to `"127.0.0.1:0"` asks the OS for an EPHEMERAL PORT -- an unused
// local port chosen automatically by the kernel. Using port `0` ensures tests
// and demos never collide with another service already listening on the box.
//
// GRACEFUL SHUTDOWN uses a `tokio::sync::watch::channel(false)`: when the
// caller sends `true`, the accept loop stops accepting new sockets, every
// active connection task wakes up and exits its loop, and the server task
// awaits all spawned connection handles before returning.
async fn spawn_echo_server(
    bind_addr: &str,
    read_timeout: Duration,
) -> io::Result<(SocketAddr, watch::Sender<bool>, JoinHandle<()>)> {
    let listener = TcpListener::bind(bind_addr).await?;
    let local_addr = listener.local_addr()?;
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let server_handle = tokio::spawn(async move {
        let mut client_handles: Vec<JoinHandle<()>> = Vec::new();

        loop {
            tokio::select! {
                biased;
                changed = shutdown_rx.changed() => {
                    if changed.is_err() || *shutdown_rx.borrow() {
                        break;
                    }
                }
                accepted = listener.accept() => {
                    match accepted {
                        Ok((stream, _peer)) => {
                            let conn_shutdown = shutdown_rx.clone();
                            client_handles.push(tokio::spawn(async move {
                                let _ = handle_connection(stream, conn_shutdown, read_timeout).await;
                            }));
                        }
                        Err(_) => break,
                    }
                }
            }
        }

        // Wait for every spawned client task to finish cleaning up.
        for handle in client_handles {
            let _ = handle.await;
        }
    });

    Ok((local_addr, shutdown_tx, server_handle))
}

// Async TCP client: connects, sends each line terminated by `\n`, reads back
// one framed reply per line, and enforces `io_timeout` on the entire session.
async fn send_echo_lines(
    addr: SocketAddr,
    lines: &[&str],
    io_timeout: Duration,
) -> io::Result<Vec<String>> {
    let session = async {
        let mut stream = TcpStream::connect(addr).await?;
        let (read_half, mut write_half) = stream.split();
        let mut reader = BufReader::new(read_half);
        let mut replies = Vec::with_capacity(lines.len());
        let mut buf = String::new();

        for &msg in lines {
            let frame = format!("{msg}\n");
            write_half.write_all(frame.as_bytes()).await?;
            write_half.flush().await?;

            buf.clear();
            let n = reader.read_line(&mut buf).await?;
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "server closed connection before replying",
                ));
            }
            replies.push(buf.trim_end_matches(['\r', '\n']).to_string());
        }

        // Half-close our write side so the server sees EOF immediately.
        write_half.shutdown().await?;
        Ok(replies)
    };

    match timeout(io_timeout, session).await {
        Ok(result) => result,
        Err(_) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "TCP client request timed out",
        )),
    }
}

// Deterministic timeout test helper: starts a listener that accepts one
// connection and holds the socket open without writing a single byte, proving
// our client's timeout fires cleanly instead of hanging.
async fn verify_silent_peer_times_out() -> io::Result<bool> {
    let silent_listener = TcpListener::bind("127.0.0.1:0").await?;
    let silent_addr = silent_listener.local_addr()?;
    let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();

    let peer_task = tokio::spawn(async move {
        if let Ok((_socket, _)) = silent_listener.accept().await {
            let _ = done_rx.await;
        }
    });

    let result = send_echo_lines(silent_addr, &["ping"], Duration::from_millis(25)).await;
    let _ = done_tx.send(());
    let _ = peer_task.await;

    Ok(matches!(
        result,
        Err(ref err) if err.kind() == io::ErrorKind::TimedOut
    ))
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let (addr, shutdown_tx, server_handle) =
        spawn_echo_server("127.0.0.1:0", SERVER_READ_TIMEOUT).await?;
    assert_ne!(addr.port(), 0);
    println!("Echo server bound to local ephemeral port.");

    let (client_a, client_b) = tokio::join!(
        send_echo_lines(addr, &["hello", "rust"], CLIENT_IO_TIMEOUT),
        send_echo_lines(addr, &["async", "tcp"], CLIENT_IO_TIMEOUT),
    );
    println!("Client A replies: {:?}", client_a?);
    println!("Client B replies: {:?}", client_b?);

    let timed_out = verify_silent_peer_times_out().await?;
    println!("Silent peer timed out cleanly: {timed_out}");

    let _ = shutdown_tx.send(true);
    timeout(CLIENT_IO_TIMEOUT, server_handle)
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "server shutdown timed out"))?
        .map_err(|_| io::Error::other("server task panicked"))?;
    println!("Server shut down gracefully.");

    Ok(())
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. TCP is a raw byte stream, not a message stream; always frame messages
//    (e.g. newline-delimited lines via `BufReader::read_line`) and strip both
//    `\r` and `\n`.
// 2. Bind `"127.0.0.1:0"` in tests and local demos so the OS allocates a free
//    ephemeral port with zero port conflicts.
// 3. Wrap network reads and client sessions in `tokio::time::timeout` so a
//    silent or stalled peer returns `ErrorKind::TimedOut` instead of hanging.
// 4. Coordinate graceful shutdown with a `tokio::sync::watch` channel and
//    `tokio::select!`, then await active connection handles before exiting.

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn concurrent_clients_receive_framed_echoes_and_server_shuts_down() {
        let (addr, shutdown_tx, server_handle) =
            spawn_echo_server("127.0.0.1:0", SERVER_READ_TIMEOUT)
                .await
                .expect("server should bind");

        let (r1, r2, r3) = tokio::join!(
            send_echo_lines(addr, &["alpha", "beta"], CLIENT_IO_TIMEOUT),
            send_echo_lines(addr, &["gamma"], CLIENT_IO_TIMEOUT),
            send_echo_lines(addr, &["one", "two", "three"], CLIENT_IO_TIMEOUT),
        );

        assert_eq!(r1.expect("c1"), vec!["echo: alpha", "echo: beta"]);
        assert_eq!(r2.expect("c2"), vec!["echo: gamma"]);
        assert_eq!(
            r3.expect("c3"),
            vec!["echo: one", "echo: two", "echo: three"]
        );

        let _ = shutdown_tx.send(true);
        timeout(CLIENT_IO_TIMEOUT, server_handle)
            .await
            .expect("server should shut down within timeout")
            .expect("server task should not panic");
    }

    #[tokio::test]
    async fn crlf_frames_are_trimmed_cleanly() {
        let (addr, shutdown_tx, server_handle) =
            spawn_echo_server("127.0.0.1:0", SERVER_READ_TIMEOUT)
                .await
                .expect("server should bind");

        let mut stream = TcpStream::connect(addr).await.expect("connect");
        stream
            .write_all(b"windows line\r\n")
            .await
            .expect("write crlf");
        stream.flush().await.expect("flush");

        let mut reader = BufReader::new(stream);
        let mut reply = String::new();
        let n = timeout(CLIENT_IO_TIMEOUT, reader.read_line(&mut reply))
            .await
            .expect("read timeout")
            .expect("read ok");
        assert!(n > 0);
        assert_eq!(reply, "echo: windows line\n");

        let _ = shutdown_tx.send(true);
        timeout(CLIENT_IO_TIMEOUT, server_handle)
            .await
            .expect("shutdown timeout")
            .expect("server join");
    }

    #[tokio::test]
    async fn silent_peer_triggers_timed_out_error() {
        let timed_out = verify_silent_peer_times_out()
            .await
            .expect("timeout test should succeed");
        assert!(timed_out);
    }
}
