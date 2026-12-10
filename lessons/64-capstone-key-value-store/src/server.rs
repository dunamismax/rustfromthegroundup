//! Concurrent async TCP server and client for the key-value store.
//!
//! Multiple clients connect simultaneously over TCP. Each connection runs in
//! its own `tokio::spawn` task, reads length-bounded protocol lines, and runs
//! storage engine operations on `Arc<Mutex<KvStore>>` via `spawn_blocking` so
//! disk I/O (`write_all`, `sync_data`, `compact`) never blocks Tokio's async
//! worker threads.

use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::timeout;

use crate::protocol::{
    MAX_LINE_BYTES, Request, Response, format_request, format_response, parse_request,
    parse_response,
};
use crate::store::KvStore;

const CLIENT_IO_TIMEOUT: Duration = Duration::from_secs(5);

/// Running async TCP key-value server with graceful shutdown.
pub struct KvServer {
    addr: SocketAddr,
    shutdown_tx: watch::Sender<bool>,
    task: JoinHandle<Result<(), io::Error>>,
}

impl KvServer {
    /// Binds to `addr` (use `"127.0.0.1:0"` in tests for an OS-assigned port)
    /// and starts serving concurrent clients against `store`.
    pub async fn bind(addr: &str, store: KvStore) -> Result<Self, io::Error> {
        let listener = TcpListener::bind(addr).await?;
        let local_addr = listener.local_addr()?;
        let state = Arc::new(Mutex::new(store));
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let task = tokio::spawn(run_accept_loop(listener, state, shutdown_rx));

        Ok(Self {
            addr: local_addr,
            shutdown_tx,
            task,
        })
    }

    /// Returns the actual bound socket address (useful when binding port `0`).
    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Signals every listener and client task to stop, then awaits clean exit.
    ///
    /// Waiting for every task to exit guarantees all `Arc<Mutex<KvStore>>`
    /// clones are dropped and the log file handle is closed before returning.
    pub async fn shutdown(self) -> Result<(), io::Error> {
        let _ = self.shutdown_tx.send(true);
        self.task
            .await
            .map_err(|err| io::Error::other(format!("server task panicked: {err}")))?
    }
}

async fn run_accept_loop(
    listener: TcpListener,
    state: Arc<Mutex<KvStore>>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), io::Error> {
    let mut clients = JoinSet::new();

    loop {
        tokio::select! {
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                let (stream, _peer) = accepted?;
                let store = Arc::clone(&state);
                let client_shutdown = shutdown_rx.clone();
                clients.spawn(async move {
                    let _ = handle_client(stream, store, client_shutdown).await;
                });
            }
            Some(_finished) = clients.join_next(), if !clients.is_empty() => {
                // Reap completed client tasks so the JoinSet never grows unbounded.
            }
        }
    }

    // Wait for every active client task to observe the shutdown signal and exit.
    while clients.join_next().await.is_some() {}
    Ok(())
}

async fn handle_client(
    stream: TcpStream,
    state: Arc<Mutex<KvStore>>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), io::Error> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);

    loop {
        let line_result = tokio::select! {
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
                continue;
            }
            res = read_bounded_line(&mut reader, MAX_LINE_BYTES) => res,
        };

        let raw_line = match line_result {
            Ok(BoundedLine::Eof) => break,
            Ok(BoundedLine::Line(line)) => line,
            Ok(BoundedLine::TooLong) => {
                let err_wire = format_response(&Response::Err(format!(
                    "line exceeds maximum length of {MAX_LINE_BYTES} bytes"
                )));
                write_half.write_all(err_wire.as_bytes()).await?;
                write_half.write_all(b"\n").await?;
                write_half.flush().await?;
                break;
            }
            Err(err) => return Err(err),
        };

        let request = match parse_request(&raw_line) {
            Ok(req) => req,
            Err(msg) => {
                let wire = format_response(&Response::Err(msg));
                write_half.write_all(wire.as_bytes()).await?;
                write_half.write_all(b"\n").await?;
                write_half.flush().await?;
                continue;
            }
        };

        let is_quit = matches!(request, Request::Quit);
        let response = if is_quit {
            Response::Bye
        } else if matches!(request, Request::Ping) {
            Response::Pong
        } else {
            let store = Arc::clone(&state);
            match tokio::task::spawn_blocking(move || apply_request(&store, request)).await {
                Ok(resp) => resp,
                Err(err) => Response::Err(format!("storage worker error: {err}")),
            }
        };

        let wire = format_response(&response);
        write_half.write_all(wire.as_bytes()).await?;
        write_half.write_all(b"\n").await?;
        write_half.flush().await?;

        if is_quit {
            break;
        }
    }

    Ok(())
}

fn apply_request(state: &Arc<Mutex<KvStore>>, request: Request) -> Response {
    let Ok(mut store) = state.lock() else {
        return Response::Err("storage lock poisoned".to_string());
    };

    match request {
        Request::Ping => Response::Pong,
        Request::Quit => Response::Bye,
        Request::Get { key } => match store.get(&key) {
            Some(value) => Response::Value(value.to_string()),
            None => Response::NotFound,
        },
        Request::Set { key, value } => match store.set(key, value) {
            Ok(()) => Response::Ok,
            Err(err) => Response::Err(err.to_string()),
        },
        Request::Del { key } => match store.del(&key) {
            Ok(true) => Response::Deleted,
            Ok(false) => Response::NotFound,
            Err(err) => Response::Err(err.to_string()),
        },
        Request::Compact => match store.compact() {
            Ok(stats) => Response::Compacted {
                before_bytes: stats.before_bytes,
                after_bytes: stats.after_bytes,
                live_keys: stats.live_keys,
            },
            Err(err) => Response::Err(err.to_string()),
        },
        Request::Stats => {
            let stats = store.stats();
            Response::Stats {
                live_keys: stats.live_keys,
                log_bytes: stats.log_bytes,
            }
        }
    }
}

enum BoundedLine {
    Eof,
    Line(String),
    TooLong,
}

async fn read_bounded_line<R: AsyncRead + Unpin>(
    reader: &mut BufReader<R>,
    max_bytes: usize,
) -> Result<BoundedLine, io::Error> {
    let mut buf = Vec::new();
    let limit = u64::try_from(max_bytes + 1).unwrap_or(u64::MAX);
    let n = reader.take(limit).read_until(b'\n', &mut buf).await?;
    if n == 0 {
        return Ok(BoundedLine::Eof);
    }
    if buf.len() > max_bytes && !buf.ends_with(b"\n") {
        return Ok(BoundedLine::TooLong);
    }
    let line = String::from_utf8(buf)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UTF-8 line"))?;
    Ok(BoundedLine::Line(line))
}

/// Async TCP client for talking to `KvServer` from the CLI or tests.
pub struct KvClient {
    reader: BufReader<tokio::net::tcp::OwnedReadHalf>,
    writer: tokio::net::tcp::OwnedWriteHalf,
}

impl KvClient {
    /// Connects to a running `KvServer` at `addr` with a 5-second timeout.
    pub async fn connect(addr: &str) -> Result<Self, String> {
        let stream = timeout(CLIENT_IO_TIMEOUT, TcpStream::connect(addr))
            .await
            .map_err(|_| format!("failed to connect to {addr}: timed out"))?
            .map_err(|err| format!("failed to connect to {addr}: {err}"))?;
        let (read_half, write_half) = stream.into_split();
        Ok(Self {
            reader: BufReader::new(read_half),
            writer: write_half,
        })
    }

    /// Sends one `Request` and waits for the matching `Response` with a timeout.
    pub async fn send(&mut self, request: &Request) -> Result<Response, String> {
        let wire = format_request(request);
        timeout(CLIENT_IO_TIMEOUT, async {
            self.writer.write_all(wire.as_bytes()).await?;
            self.writer.write_all(b"\n").await?;
            self.writer.flush().await
        })
        .await
        .map_err(|_| "timed out sending request".to_string())?
        .map_err(|err| format!("failed to write request: {err}"))?;

        let raw = timeout(
            CLIENT_IO_TIMEOUT,
            read_bounded_line(&mut self.reader, MAX_LINE_BYTES),
        )
        .await
        .map_err(|_| "timed out waiting for server response".to_string())?
        .map_err(|err| format!("failed to read server response: {err}"))?;

        match raw {
            BoundedLine::Eof => Err("server closed connection unexpectedly".to_string()),
            BoundedLine::TooLong => Err("server response exceeded maximum line length".to_string()),
            BoundedLine::Line(line) => parse_response(&line),
        }
    }

    /// Sends `PING`.
    pub async fn ping(&mut self) -> Result<Response, String> {
        self.send(&Request::Ping).await
    }

    /// Sends `SET <key> <value>`.
    pub async fn set(&mut self, key: &str, value: &str) -> Result<Response, String> {
        self.send(&Request::Set {
            key: key.to_string(),
            value: value.to_string(),
        })
        .await
    }

    /// Sends `GET <key>`.
    pub async fn get(&mut self, key: &str) -> Result<Response, String> {
        self.send(&Request::Get {
            key: key.to_string(),
        })
        .await
    }

    /// Sends `DEL <key>`.
    pub async fn del(&mut self, key: &str) -> Result<Response, String> {
        self.send(&Request::Del {
            key: key.to_string(),
        })
        .await
    }

    /// Sends `COMPACT`.
    pub async fn compact(&mut self) -> Result<Response, String> {
        self.send(&Request::Compact).await
    }

    /// Sends `STATS`.
    pub async fn stats(&mut self) -> Result<Response, String> {
        self.send(&Request::Stats).await
    }

    /// Sends `QUIT`.
    pub async fn quit(&mut self) -> Result<Response, String> {
        self.send(&Request::Quit).await
    }
}
