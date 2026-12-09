//! Async multi-client chat server built on `tokio::net` and `tokio::sync::broadcast`.

use std::collections::BTreeMap;
use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::protocol::{ChatEvent, ClientCommand, parse_command, validate_nickname};

const BROADCAST_CAPACITY: usize = 64;
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

// Shared room state protected by `Arc` + `Mutex` + `AtomicU64` and a
// BROADCAST CHANNEL (`tokio::sync::broadcast`).
//
// Unlike `mpsc` (many senders, one receiver), a broadcast channel is
// multi-producer, multi-consumer: every connected client task subscribes to
// receive a clone of every room event.
struct RoomState {
    next_id: AtomicU64,
    users: Mutex<BTreeMap<u64, String>>,
    tx: broadcast::Sender<ChatEvent>,
}

impl RoomState {
    fn new() -> Self {
        let (tx, _) = broadcast::channel(BROADCAST_CAPACITY);
        Self {
            next_id: AtomicU64::new(1),
            users: Mutex::new(BTreeMap::new()),
            tx,
        }
    }

    fn join(&self) -> (u64, String) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let nick = format!("guest-{id}");
        self.users
            .lock()
            .expect("users mutex should not be poisoned")
            .insert(id, nick.clone());
        (id, nick)
    }

    fn rename(&self, id: u64, raw_nick: &str) -> Result<(String, String), String> {
        let new_nick = validate_nickname(raw_nick)?;
        let mut users = self
            .users
            .lock()
            .expect("users mutex should not be poisoned");

        let taken = users.iter().any(|(&other_id, existing)| {
            other_id != id && existing.eq_ignore_ascii_case(&new_nick)
        });
        if taken {
            return Err(format!("nickname '{new_nick}' is already taken"));
        }

        let old_nick = users.insert(id, new_nick.clone()).unwrap_or_default();
        Ok((old_nick, new_nick))
    }

    fn remove(&self, id: u64) -> Option<String> {
        self.users
            .lock()
            .expect("users mutex should not be poisoned")
            .remove(&id)
    }

    fn current_nick(&self, id: u64) -> String {
        self.users
            .lock()
            .expect("users mutex should not be poisoned")
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("guest-{id}"))
    }

    fn online_sorted(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .users
            .lock()
            .expect("users mutex should not be poisoned")
            .values()
            .cloned()
            .collect();
        names.sort();
        names
    }

    fn broadcast(&self, sender_id: u64, line: String) {
        // Ignore `SendError`: it simply means no other receivers are subscribed yet.
        let _ = self.tx.send(ChatEvent { sender_id, line });
    }
}

async fn write_line<W: AsyncWriteExt + Unpin>(writer: &mut W, text: &str) -> io::Result<()> {
    let frame = format!("{text}\n");
    writer.write_all(frame.as_bytes()).await?;
    writer.flush().await
}

async fn handle_client(
    mut stream: TcpStream,
    state: Arc<RoomState>,
    mut shutdown: watch::Receiver<bool>,
) {
    // Subscribe BEFORE broadcasting join so this client never misses events
    // emitted immediately after it joins.
    let mut rx = state.tx.subscribe();
    let (id, initial_nick) = state.join();
    let (read_half, mut write_half) = stream.split();
    let mut reader = BufReader::new(read_half);

    if write_line(&mut write_half, &format!("* welcome {initial_nick}"))
        .await
        .is_err()
    {
        let _ = state.remove(id);
        return;
    }

    state.broadcast(id, format!("* {initial_nick} joined"));

    let mut line = String::new();
    loop {
        line.clear();
        tokio::select! {
            biased;
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            event = rx.recv() => {
                match event {
                    Ok(ev) if ev.sender_id != id => {
                        if write_line(&mut write_half, &ev.line).await.is_err() {
                            break;
                        }
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            read_res = reader.read_line(&mut line) => {
                match read_res {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let Some(cmd) = parse_command(&line) else {
                            continue;
                        };
                        match cmd {
                            ClientCommand::Nick(requested) => {
                                match state.rename(id, &requested) {
                                    Ok((old, new)) => {
                                        if old != new {
                                            state.broadcast(id, format!("* {old} is now {new}"));
                                        }
                                        if write_line(&mut write_half, &format!("* nick changed to {new}"))
                                            .await
                                            .is_err()
                                        {
                                            break;
                                        }
                                    }
                                    Err(reason) => {
                                        if write_line(&mut write_half, &format!("! error: {reason}"))
                                            .await
                                            .is_err()
                                        {
                                            break;
                                        }
                                    }
                                }
                            }
                            ClientCommand::Who => {
                                let roster = state.online_sorted().join(", ");
                                if write_line(&mut write_half, &format!("* online: {roster}"))
                                    .await
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            ClientCommand::Quit => {
                                let _ = write_line(&mut write_half, "* bye").await;
                                break;
                            }
                            ClientCommand::Say(text) => {
                                let nick = state.current_nick(id);
                                state.broadcast(id, format!("[{nick}] {text}"));
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(last_nick) = state.remove(id) {
        state.broadcast(id, format!("* {last_nick} left"));
    }
}

/// A running async multi-client TCP chat server with graceful shutdown.
pub struct ChatServer {
    addr: SocketAddr,
    shutdown_tx: watch::Sender<bool>,
    handle: JoinHandle<()>,
}

impl ChatServer {
    /// Binds `bind_addr` (use `"127.0.0.1:0"` for a free ephemeral port) and
    /// spawns the accept loop.
    pub async fn start(bind_addr: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(bind_addr).await?;
        let addr = listener.local_addr()?;
        let state = Arc::new(RoomState::new());
        let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

        let handle = tokio::spawn(async move {
            let mut client_tasks: Vec<JoinHandle<()>> = Vec::new();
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
                                let task_state = Arc::clone(&state);
                                let task_shutdown = shutdown_rx.clone();
                                client_tasks.push(tokio::spawn(async move {
                                    handle_client(stream, task_state, task_shutdown).await;
                                }));
                            }
                            Err(_) => break,
                        }
                    }
                }
            }

            for task in client_tasks {
                let _ = task.await;
            }
        });

        Ok(Self {
            addr,
            shutdown_tx,
            handle,
        })
    }

    /// Returns the local socket address the server is listening on.
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Signals every active client handler to stop and awaits full cleanup.
    pub async fn shutdown(self) -> io::Result<()> {
        let _ = self.shutdown_tx.send(true);
        timeout(SHUTDOWN_TIMEOUT, self.handle)
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "chat server shutdown timed out"))?
            .map_err(|_| io::Error::other("chat server task panicked"))
    }
}
