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
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinHandle;

async fn serve_client(
    mut stream: TcpStream,
    mut shutdown: watch::Receiver<bool>,
) -> io::Result<()> {
    let (read_half, mut write_half) = stream.split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    loop {
        line.clear();
        let n = tokio::select! {
            biased;
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
                continue;
            }
            res = reader.read_line(&mut line) => res?,
        };
        if n == 0 {
            break;
        }
        let upper = line.trim_end_matches(['\r', '\n']).to_uppercase();
        let frame = format!("{upper}\n");
        write_half.write_all(frame.as_bytes()).await?;
        write_half.flush().await?;
    }
    Ok(())
}

pub async fn start_uppercase_server()
-> io::Result<(SocketAddr, watch::Sender<bool>, JoinHandle<()>)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let handle = tokio::spawn(async move {
        let mut tasks = Vec::new();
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
                        Ok((stream, _)) => {
                            let rx = shutdown_rx.clone();
                            tasks.push(tokio::spawn(async move {
                                let _ = serve_client(stream, rx).await;
                            }));
                        }
                        Err(_) => break,
                    }
                }
            }
        }
        for task in tasks {
            let _ = task.await;
        }
    });

    Ok((addr, shutdown_tx, handle))
}
