# Lesson 53: Chat Server

> **What you'll learn:** combining `tokio::net`, `tokio::sync::broadcast`, `tokio::sync::watch`, `Arc<Mutex<_>>`, `AtomicU64`, and `tokio::select!` into a real multi-client async TCP chat server with nicknames (`/nick`), `/who`, `/quit`, room broadcast, graceful shutdown, and a deterministic multi-client integration test.
>
> **Before you start:** [Lesson 41: Command-Line Arguments](41-command-line-arguments.md), [Lesson 49: Shared State](49-shared-state.md), and [Lesson 52: Async Networking](52-async-networking.md).

This Part 6 project pulls together everything from Lessons 47-52 into a real
concurrent network service. Multiple TCP clients connect at once, pick unique
nicknames with `/nick`, list connected users with `/who`, broadcast chat
messages to the rest of the room, and disconnect cleanly via `/quit` or socket
close.

## Architecture Across Four Focused Files

- **`src/protocol.rs`:** Pure, synchronous line parsing (`ClientCommand`) and
  nickname validation (`1..=20` ASCII letters, digits, `_`, or `-`), trivially
  unit-tested without sockets.
- **`src/server.rs`:** Shared `RoomState` (`AtomicU64` client IDs,
  `Mutex<BTreeMap<u64, String>>` roster, and a **broadcast channel**
  `tokio::sync::broadcast::Sender<ChatEvent>`) plus `ChatServer`, which accepts
  sockets and coordinates graceful shutdown via `tokio::sync::watch`.
- **`src/lib.rs`:** `ChatClient` (wrapping `OwnedReadHalf` / `OwnedWriteHalf`
  with per-operation timeouts) and `run_demo_session()` for an instant
  self-contained loopback transcript.
- **`src/main.rs`:** Thin `clap` CLI that runs the demo by default or listens
  for real terminal clients with `--serve 127.0.0.1:7000`.
- **`tests/chat_integration.rs`:** Connects three real TCP clients to an
  ephemeral port (`127.0.0.1:0`) and verifies join notices, nicknames,
  case-insensitive duplicate rejection, `/who`, broadcasts, `/quit`, abrupt
  disconnects, and graceful shutdown -- with **zero `sleep` calls** and strict
  timeouts on every await.

## Why Order of Operations Prevents Races

Two small choices make this server completely deterministic under load:

1. **Subscribe before broadcasting join:** each client calls
   `state.tx.subscribe()` *before* writing `"* welcome ..."` or broadcasting
   its join event, so no message can slip into a gap between connecting and
   subscribing.
2. **Broadcast state changes before replying to the caller:** when a client
   runs `/nick ada`, the server broadcasts `"* guest-1 is now ada"` before
   sending `"* nick changed to ada"` back to Ada, guaranteeing causal ordering
   if Ada immediately sends a chat message afterward.

## Full Source

### `src/protocol.rs`

```rust,noplayground
{{#include ../../lessons/53-chat-server/src/protocol.rs}}
```

### `src/server.rs`

```rust,noplayground
{{#include ../../lessons/53-chat-server/src/server.rs}}
```

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/53-chat-server/src/lib.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/53-chat-server/src/main.rs}}
```

### `tests/chat_integration.rs`

```rust,noplayground
{{#include ../../lessons/53-chat-server/tests/chat_integration.rs}}
```

## Run It

Run the built-in two-client demonstration:

```sh
cargo run -p l53-chat-server
```

You should see:

```text
ada welcome: * welcome guest-1
bob welcome: * welcome guest-2
ada rename: * nick changed to ada
bob saw rename: * guest-1 is now ada
bob rename: * nick changed to bob
ada saw who: * online: ada, bob
bob heard: [ada] Hello from Rust!
ada heard: [bob] Async broadcast works!
ada saw leave: * bob left
Chat server shut down cleanly.
```

To chat interactively from multiple terminals (using `nc 127.0.0.1 7000` or
`telnet 127.0.0.1 7000`), start the live server:

```sh
cargo run -p l53-chat-server -- --serve 127.0.0.1:7000
```

Run the unit and multi-client integration tests with:

```sh
cargo test -p l53-chat-server
```

## Check Yourself

<!-- course:quiz 53-chat-server -->

## Try It Yourself

### Exercise 1: Chat Command Parser and Nickname Validator

Implement `parse_line(raw: &str) -> Option<Command>` and
`validate_nick(raw: &str) -> Result<String, String>`:
- `parse_line` trims `\r`, `\n`, and outer whitespace, returns `None` on
  blank lines, parses `"/nick <rest>"` into `Command::Nick(rest.trim().to_string())`,
  `"/who"` into `Command::Who`, `"/quit"` into `Command::Quit`, and anything
  else into `Command::Say(trimmed.to_string())`.
- `validate_nick` trims `raw` and accepts only 1..=20 ASCII letters, digits,
  `'_'`, or `'-'`, returning `Err(...)` otherwise.

<!-- course:exercise 53-chat-server/1-chat-command-parser -->

### Exercise 2: Thread-Safe Chat Room Roster

Implement `Roster` (backed by `Mutex<BTreeMap<u64, String>>`):
- `join(&self, id: u64) -> String` inserts `"guest-{id}"` and returns it.
- `rename(&self, id: u64, new_name: &str) -> Result<String, String>` rejects
  missing `id`, rejects case-insensitive duplicates held by another `id`,
  updates the stored name, and returns the previous name.
- `leave(&self, id: u64) -> Option<String>` removes `id` and returns its
  last nickname.
- `online(&self) -> Vec<String>` returns all current nicknames sorted
  alphabetically.

<!-- course:exercise 53-chat-server/2-room-roster -->

### Exercise 3: Broadcast Channel Fan-Out

Write `pub async fn fanout_messages(subscribers: usize, messages: &[&str]) -> Vec<Vec<String>>`:
- Return an empty vector when `subscribers == 0`.
- Create a `tokio::sync::broadcast::channel` with capacity at least
  `messages.len().max(1)`.
- Subscribe all `subscribers` receivers BEFORE sending any messages, spawn
  one task per receiver to collect every message until `Closed`, then send
  each message, drop the sender, and await all subscriber tasks in order.

<!-- course:exercise 53-chat-server/3-broadcast-fanout -->
