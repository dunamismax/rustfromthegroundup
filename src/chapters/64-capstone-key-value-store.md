# Lesson 64: Capstone: Key-Value Store

> **What you'll learn:** designing, implementing, testing, fuzzing, and benchmarking a complete persistent key-value store from scratch -- combining a CRC-32 checksummed append-only log, crash recovery for torn writes, atomic log compaction, a line-based TCP protocol, a concurrent async `tokio` server, a `clap` CLI client, `proptest` invariants, `cargo-fuzz`, and an `Instant` + `black_box` microbenchmark.
>
> **Before you start:** [Lesson 40: Error Types](40-error-types.md), [Lesson 42: Files and I/O](42-files-and-io.md), [Lesson 53: Chat Server](53-chat-server.md), [Lesson 61: Benchmarking and Profiling](61-benchmarking-and-profiling.md), and [Lesson 63: Fuzzing and Property Tests](63-fuzzing-and-property-tests.md).

This capstone ties together everything from Parts 1 through 8 into one cohesive
systems program. Before reading the full source below, walk through the five
design decisions in order -- you have every tool needed to build your own
implementation from this blueprint first, then compare it with the reference
code.

## Design Step 1: On-Disk Binary Frame and CRC-32 Checksums (`src/log.rs`)

Why use an **append-only log** instead of overwriting JSON in place on every
write? Rewriting an entire file on each `SET` is `O(N)` per write and risks
destroying the whole database if power fails mid-write. Appending one fixed-header
record to the end of a file is `O(1)`, and a crash mid-write can only ever leave
an incomplete **torn write** at the tail of the log:

```text
+------------+------+-----------+-----------+---------------+-----------------+
| crc32 (4B) | op   | key_len   | val_len   | key UTF-8     | value UTF-8     |
| u32 LE     | 1B   | u32 LE    | u32 LE    | (key_len B)   | (val_len B)     |
+------------+------+-----------+-----------+---------------+-----------------+
|<-- checksum covers every byte from `op` through the end of `value` ------->|
```

Four small rules make the codec rock-solid and fuzz-safe:

1. **Two opcodes:** `OP_SET = 1` writes a key and value; `OP_DEL = 2` appends a
   **tombstone** (`val_len = 0`) so replay knows a key was removed.
2. **Per-record CRC-32:** IEEE 802.3 CRC-32 (polynomial `0xEDB8_8320`, verified
   against `crc32(b"123456789") == 0xCBF4_3926`) covers every byte after the
   4-byte checksum field. A flipped bit anywhere in an older record triggers
   `StoreError::CorruptRecord` instead of silently returning bad data.
3. **Checked bounds before slicing:** `decode_next` rejects unknown opcodes,
   zero-length keys, non-zero `DEL` values, and sizes above `MAX_KEY_LEN` (4 KiB)
   or `MAX_VALUE_LEN` (1 MiB) using `checked_add` *before* indexing. A corrupt
   or fuzzed header declaring `u32::MAX` bytes never overflows or triggers OOM.
4. **Pure, I/O-free module:** `log.rs` takes `&[u8]` and returns `DecodeOutcome`
   and `ReplayResult`, so unit tests, `proptest`, and `cargo-fuzz` can hammer it
   millions of times without touching the filesystem.

## Design Step 2: Crash Recovery and Atomic Compaction (`src/store.rs`)

`KvStore` pairs the append-only log file with an in-memory `BTreeMap<String, String>`
index so `get()` runs in `O(log N)` with zero disk reads:

- **Crash recovery on `open()`:** `KvStore::open` reads the log, runs
  `replay_bytes`, and checks `truncated_tail_bytes`. If a prior process crashed
  mid-write and left partial bytes at EOF, `open` truncates the file back to
  `valid_bytes` with `file.set_len(valid_bytes)` and `file.sync_data()`, then
  seeks to `valid_bytes` so future appends land on a clean frame boundary.
- **Durability modes:** `Durability::Fsync` (the default) flushes and calls
  `sync_data()` after every write; `Durability::Buffered` flushes into the OS
  page cache without per-write `fsync` for fast bulk loads and benchmarks.
- **Atomic compaction (`compact()`):** Overwrites and tombstones grow the log
  over time. `compact()` writes only the live keys from `self.index` into a
  sibling temp file (`<path>.compact.tmp`), calls `sync_data()`, closes the
  active file handle (`drop(self.file.take())` -- required on Windows so
  renaming over the target path succeeds), renames the temp file over the log,
  and reopens the handle at EOF.

## Design Step 3: Line-Based Wire Protocol (`src/protocol.rs`)

Separating the wire format into a pure synchronous module lets you test every
edge case without opening a single socket:

```text
Client -> Server                Server -> Client
------------------------------  -----------------------------------------
PING                            PONG
SET <key> <value>               OK | ERR <reason>
GET <key>                       VALUE <value> | NOT_FOUND | ERR <reason>
DEL <key>                       DELETED | NOT_FOUND | ERR <reason>
COMPACT                         COMPACTED <before> <after> <live_keys>
STATS                           STATS keys=<n> bytes=<b>
QUIT                            BYE
```

Using `split_once(' ')` for `SET` isolates `<key>` (validated to contain no
whitespace) while preserving spaces inside `<value>` (such as
`SET greeting Hello from Rust!`). Unknown or malformed lines return `ERR <reason>`
without dropping the TCP connection.

## Design Step 4: Concurrent Async Server and CLI Client (`src/server.rs`, `src/main.rs`)

- **One task per connection:** `KvServer::bind` runs an accept loop tracked by
  `tokio::task::JoinSet` and coordinated with a `tokio::sync::watch` shutdown
  channel. Waiting for every client task in `shutdown()` guarantees all
  `Arc<Mutex<KvStore>>` clones are dropped before `shutdown()` returns.
- **Never block async workers on disk I/O:** Each mutating command runs inside
  `tokio::task::spawn_blocking`, locking `Arc<Mutex<KvStore>>` on Tokio's
  blocking pool so `fsync` and `compact` never stall other connections.
- **Bounded line reads:** `read_bounded_line` caps reads at `MAX_LINE_BYTES`
  (65,536 bytes) using `AsyncReadExt::take`, preventing a client that omits `\n`
  from exhausting server memory.
- **Thin CLI (`src/main.rs`):** `clap` exposes `demo` (default), `serve`,
  `ping`, `set`, `get`, `del`, `compact`, `stats`, and `bench`, all delegating
  straight to `KvServer`, `KvClient`, and `run_benchmark`.

## Design Step 5: Layered Verification (Tests, `proptest`, `cargo-fuzz`, and Benchmarks)

Every technique from Part 8 pulls real weight here:

1. **Exhaustive truncation test:** `log::tests` encodes 3 records and replays
   `&full[..cut]` for *every* byte offset `0..=full.len()`, verifying clean
   prefix recovery at every single cut point.
2. **Crash-recovery & concurrent TCP integration tests**
   (`tests/capstone_integration.rs`): appends half a record directly to the log
   file and confirms `KvStore::open` truncates and recovers; flips a bit in
   record #0 and confirms `StoreError::CorruptRecord`; spawns 8 concurrent TCP
   clients, compacts over TCP, shuts down, and reopens from disk.
3. **Property tests (`proptest`):** random `Set`/`Del` histories round-trip and
   recover at arbitrary cut ratios; random byte slices never panic.
4. **Coverage-guided fuzz target (`fuzz/fuzz_targets/kv_log.rs`):** calls
   `log::fuzz_log_bytes(data)` via `cargo xtask fuzz kv_log` on nightly Linux/macOS
   and in CI.
5. **Microbenchmark (`run_benchmark` in `src/lib.rs`):** uses `Instant` and
   `std::hint::black_box` to measure sequential `SET` throughput, in-memory
   `GET` throughput, and compaction byte savings.

## Full Source

### `src/log.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/src/log.rs}}
```

### `src/store.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/src/store.rs}}
```

### `src/protocol.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/src/protocol.rs}}
```

### `src/server.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/src/server.rs}}
```

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/src/lib.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/src/main.rs}}
```

### `tests/capstone_integration.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/tests/capstone_integration.rs}}
```

### `fuzz/fuzz_targets/kv_log.rs`

```rust,noplayground
{{#include ../../lessons/64-capstone-key-value-store/fuzz/fuzz_targets/kv_log.rs}}
```

## Run It

Run the built-in end-to-end capstone walkthrough (crash recovery, compaction,
concurrent TCP clients, reopen verification, and benchmark):

```sh
cargo run -p l64-capstone-key-value-store
```

You should see output like (throughput timings vary by machine):

```text
Crash recovery: truncated 7 torn tail byte(s), recovered 2 live key(s)
Compacted log: 133 bytes -> 65 bytes (2 live keys)
Concurrent TCP clients: 3 clients verified SET + GET
Reopened store from disk: 5 live key(s) persisted
Benchmark (200 ops):
  SET throughput: ... ops/sec (...)
  GET throughput: ... ops/sec (...)
  Compaction:     8400 bytes -> 2100 bytes (50 live keys)
```

Start a live server in one terminal and use the CLI client from a second
terminal:

```sh
cargo run -p l64-capstone-key-value-store -- serve --addr 127.0.0.1:7100 --data kv.log
```

```sh
cargo run -p l64-capstone-key-value-store -- set --addr 127.0.0.1:7100 greeting "Hello from Rust!"
cargo run -p l64-capstone-key-value-store -- get --addr 127.0.0.1:7100 greeting
cargo run -p l64-capstone-key-value-store -- stats --addr 127.0.0.1:7100
cargo run -p l64-capstone-key-value-store -- compact --addr 127.0.0.1:7100
```

Run the storage benchmark in release mode:

```sh
cargo run --release -p l64-capstone-key-value-store -- bench --ops 5000
```

Run all unit, `proptest`, crash-recovery, and concurrent TCP integration tests:

```sh
cargo test -p l64-capstone-key-value-store
```

Run the `cargo-fuzz` target against the append-only log reader (Linux/macOS with
pinned nightly):

```sh
cargo xtask fuzz kv_log
```

## Check Yourself

<!-- course:quiz 64-capstone-key-value-store -->

## Try It Yourself

### Exercise 1: Checksummed Log Frame Codec

Implement `crc32(bytes: &[u8]) -> u32`, `encode_frame(key: &str, value: &str) -> Vec<u8>`,
and `decode_frame(frame: &[u8]) -> Result<(String, String), String>` for a
simple checksummed log frame:
- Layout: `[crc32: u32 LE][key_len: u32 LE][val_len: u32 LE][key UTF-8][value UTF-8]`,
  where `crc32` uses IEEE 802.3 (`0xEDB8_8320`) over every byte after the
  4-byte checksum.
- `decode_frame` must return `Err` on short headers, truncated payloads,
  length overflow, checksum mismatch, or invalid UTF-8 -- never panicking on
  arbitrary bytes.

<!-- course:exercise 64-capstone-key-value-store/1-crc-framed-record -->

### Exercise 2: Crash-Safe Log Replay and Compaction

Implement `replay_log(lines: &[&str]) -> (BTreeMap<String, String>, usize)`
and `compact_records(entries: &BTreeMap<String, String>) -> Vec<String>` for
a text write-ahead log where each complete record is either
`"SET:<key>:<value>;OK"` or `"DEL:<key>;OK"`:
- Any line missing the `";OK"` commit suffix represents a torn write from a
  crash: ignore it, count it in the returned `truncated_count` (second tuple
  element), and stop replaying.
- `compact_records` emits one `"SET:<key>:<value>;OK"` line per live entry
  in sorted key order so replaying the compacted lines reproduces the exact
  same map.

<!-- course:exercise 64-capstone-key-value-store/2-crash-recovery-replay -->

### Exercise 3: Line-Based KV Protocol Parser

Implement `parse_command(raw: &str) -> Result<Command, String>` supporting
case-insensitive commands terminated by optional `\r\n`:
- `"PING"` -> `Command::Ping`, `"STATS"` -> `Command::Stats`, `"QUIT"` ->
  `Command::Quit`.
- `"GET <key>"` -> `Command::Get(key)` and `"DEL <key>"` ->
  `Command::Del(key)` (rejecting missing or whitespace-containing keys).
- `"SET <key> <value>"` -> `Command::Set { key, value }` where `<value>`
  preserves internal spaces (rejecting missing values or whitespace inside
  `<key>`).

<!-- course:exercise 64-capstone-key-value-store/3-kv-protocol-parser -->
