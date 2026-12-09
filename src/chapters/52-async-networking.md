# Lesson 52: Async Networking

> **What you'll learn:** building an asynchronous TCP echo server and client with `tokio::net::{TcpListener, TcpStream}`, newline-delimited message framing with `BufReader`, per-operation timeouts, binding ephemeral ports (`127.0.0.1:0`), and coordinated graceful shutdown with `tokio::sync::watch`.
>
> **Before you start:** [Lesson 42: Files and I/O](42-files-and-io.md) and [Lesson 51: Async Basics](51-async-basics.md).

Networking is where `async`/`await` shines brightest: one process can serve
thousands of concurrent TCP sockets without allocating an OS thread for each
connection. (If you came from the C course, compare this with
[Lesson 26 of C From The Ground Up](https://cfromthegroundup.com/lessons/26-simple-sockets):
`tokio::net::TcpListener` replaces the manual `socket`/`bind`/`listen`/`accept`
dance across Linux, macOS, and Windows with one cross-platform async API.)

## Four Essentials of Reliable TCP Programs

1. **Framing (`BufReader::read_line`):** **TCP** is a continuous byte stream,
   not a sequence of packets. A single client write may arrive split across
   multiple `read` calls, or two writes may arrive merged into one. Using
   newline-delimited **framing** with `BufReader::read_line` and trimming
   `['\r', '\n']` turns the byte stream into clean, cross-platform messages.
2. **Ephemeral ports (`127.0.0.1:0`):** Binding port `0` asks the operating
   system to assign any free local port (**ephemeral port**), so automated
   tests can run in parallel across Linux, macOS, and Windows with zero port
   collisions.
3. **Timeouts everywhere:** Network peers can stall or vanish without sending
   a TCP close packet. Wrapping reads and client sessions in
   `tokio::time::timeout` turns a silent peer into a clean
   `io::ErrorKind::TimedOut` instead of a hang.
4. **Graceful shutdown (`tokio::sync::watch`):** Sharing a `watch::Receiver<bool>`
   across the accept loop and every connection task lets a single
   `shutdown_tx.send(true)` wake every idle task cleanly via `tokio::select!`,
   stop accepting new sockets, and await every active connection handler before
   exiting.

## Full Source

```rust,noplayground
{{#include ../../lessons/52-async-networking/src/main.rs}}
```

## Run It

```sh
cargo run -p l52-async-networking
```

You should see:

```text
Echo server bound to local ephemeral port.
Client A replies: ["echo: hello", "echo: rust"]
Client B replies: ["echo: async", "echo: tcp"]
Silent peer timed out cleanly: true
Server shut down gracefully.
```

Run the lesson's tests with:

```sh
cargo test -p l52-async-networking
```

## Check Yourself

<!-- course:quiz 52-async-networking -->

## Try It Yourself

### Exercise 1: Newline-Framed Async Line Processor

Write `pub async fn prefix_non_empty_lines<R, W>(mut reader: R, mut writer: W, prefix: &str) -> std::io::Result<usize>`
where `R: AsyncBufRead + Unpin` and `W: AsyncWrite + Unpin`:
- Read lines with `read_line` until EOF (`Ok(0)`).
- Trim trailing `\r` and `\n` from each line; skip lines that are empty
  after trimming whitespace.
- Write `"{prefix}{trimmed}\n"` to `writer` for each kept line, flush once
  at the end, and return the count of lines written.

<!-- course:exercise 52-async-networking/1-framed-line-codec -->

### Exercise 2: Graceful Uppercase TCP Server

Write `pub async fn start_uppercase_server() -> std::io::Result<(SocketAddr, watch::Sender<bool>, JoinHandle<()>)>`:
- Bind a `TcpListener` on `"127.0.0.1:0"` and return its `local_addr()`.
- Accept connections concurrently inside a spawned server task until `true`
  is sent on the `watch` channel (or the sender is dropped).
- For each client, read newline-framed lines (stripping `\r` and `\n`),
  write back `format!("{}\n", trimmed.to_uppercase())`, and flush.
- On shutdown, stop accepting and await all spawned connection tasks.

<!-- course:exercise 52-async-networking/2-uppercase-tcp-server -->

### Exercise 3: Timed Single-Line TCP Client

Write `pub async fn request_line(addr: SocketAddr, line: &str, deadline: Duration) -> std::io::Result<String>`:
- Wrap the full connect + send + read exchange in `tokio::time::timeout(deadline, ...)`,
  converting an elapsed timeout into `io::Error::new(io::ErrorKind::TimedOut, "request timed out")`.
- Send `"{line}\n"` and flush, read one reply line with `BufReader::read_line`,
  return `UnexpectedEof` if the peer closes without replying, and return the
  reply trimmed of trailing `\r` and `\n`.

<!-- course:exercise 52-async-networking/3-timed-tcp-client -->
