# Lesson 60: Debugging

> **What you'll learn:** inspecting expressions inline with `dbg!`, separating diagnostic logs on `stderr` from data on `stdout`, reading panics and `RUST_BACKTRACE`, stepping through programs in `rust-lldb` and `rust-gdb`, and locking every bug fix behind a regression test.
>
> **Before you start:** [Lesson 39: Testing](39-testing.md), [Lesson 42: Files and I/O](42-files-and-io.md), and [Lesson 59: Clippy and rustfmt](59-clippy-and-rustfmt.md).

Even with Rust's type system and borrow checker, logic bugs still happen: an
off-by-one loop bound, a misunderstood condition, or an unexpected edge case in
user input. Good debugging is a repeatable workflow rather than guesswork.

## Keeping `stdout` Clean by Logging to `stderr`

Every command-line program gets two separate output streams:

- **`stdout` (`println!`):** the actual program result (safe to pipe into
  another command or redirect to a file).
- **Standard error (`stderr`, via `eprintln!` and `dbg!`):** progress logs,
  diagnostic traces, and error messages.

Wrapping `impl Write` in a small `Logger<W>` lets `main` write to
`std::io::stderr()` while unit tests pass `&mut Vec<u8>` to check log output
without touching the terminal.

## Quick Inspection with `dbg!`

`dbg!(expr)` prints `[file:line:col] expr = value` to `stderr` (using `Debug`)
and **returns ownership of `expr`**. That means you can wrap a subexpression
right inside a formula:

```rust,ignore
let gross = dbg!(price_cents) * dbg!(quantity);
```

Watch out for one subtle detail: because `dbg!` takes ownership, calling
`dbg!(my_string);` moves `my_string` and drops it. Pass a reference
(`dbg!(&my_string);`) when inspecting non-`Copy` values you still need later,
and remove temporary `dbg!` calls before committing (Clippy's `dbg_macro` lint
catches any you forget).

## Reading Panics and `RUST_BACKTRACE`

When a panic fires, Rust prints the thread name, exact `file:line:col`, the
panic message, and a reminder to run with `RUST_BACKTRACE=1` (short call stack)
or `RUST_BACKTRACE=full` (every frame, including standard-library internals).
You can also capture a **backtrace** programmatically with
`std::backtrace::Backtrace::force_capture()` without crashing the process.

## Interactive Stepping with `rust-lldb` and `rust-gdb`

Cargo's default `dev` profile already compiles with full debug symbols. Build
your binary with `cargo build -p l60-debugging`, then launch a Rust-aware
**debugger** (which pretty-prints `String`, `Vec`, and `Option`):

```sh
rust-lldb target/debug/l60-debugging    # macOS and Linux
rust-gdb  target/debug/l60-debugging    # Linux
```

Five commands handle almost every debugging session:

| Command | Meaning |
| --- | --- |
| `b sliding_window_max` | Set a **breakpoint** at function entry |
| `r --verbose` | Run the program with arguments until a breakpoint hits |
| `n` / `s` | Step over (`next`) or step into (`step`) a line |
| `p window` | Print the value of a local variable |
| `bt` | Print the live call stack backtrace |

Once you find the root cause (such as an off-by-one loop bound that dropped the
last sliding window), write a **regression test** for that exact failing input
so the bug can never come back.

## Full Source

```rust,noplayground
{{#include ../../lessons/60-debugging/src/main.rs}}
```

## Run It

Default run (clean `stdout`, `[INFO]` note on `stderr`):

```sh
cargo run -p l60-debugging
```

Verbose trace (enables `dbg!` and `[DEBUG]` traces on `stderr` while keeping
`stdout` identical):

```sh
cargo run -p l60-debugging -- --verbose
```

You should see on `stdout`:

```text
Discounted total (cents): 2700
Backtrace captured: true
Sliding window max (k=3): [5, 8, 8, 8]
```

And on `stderr` (with `--verbose`), `dbg!` lines showing `price_cents`,
`quantity`, and `total` plus each `[DEBUG] window [...] max = ...` trace.

Run the lesson's tests with:

```sh
cargo test -p l60-debugging
```

## Check Yourself

<!-- course:quiz 60-debugging -->

## Try It Yourself

### Exercise 1: Filtering Diagnostic Log Lines

Implement `write_log_line(writer: &mut impl Write, level: LogLevel, min_level: LogLevel, msg: &str) -> io::Result<bool>`.
If `level >= min_level`, write `"[LEVEL] {msg}\n"` (using `"DEBUG"`,
`"INFO"`, or `"ERROR"`) to `writer` and return `Ok(true)`. Otherwise write
nothing and return `Ok(false)`.

<!-- course:exercise 60-debugging/1-stderr-logger -->

### Exercise 2: Fix an Off-by-One Binary Search

Implement `first_at_least(sorted: &[i32], target: i32) -> Option<usize>` to
return the smallest index `i` such that `sorted[i] >= target`, or `None` if
every element is smaller than `target` (or the slice is empty). Be careful
with empty slices, single-element slices, duplicates, and targets equal to
the last element.

<!-- course:exercise 60-debugging/2-fix-off-by-one -->

### Exercise 3: Parse a Panic Location Header

Implement `parse_panic_location(line: &str) -> Option<(&str, u32, u32)>`
that parses a Rust panic header line such as
`"thread 'main' panicked at src/main.rs:42:9:"` and returns
`Some(("src/main.rs", 42, 9))`. Return `None` if the line does not contain
`"panicked at "` followed by `file:line:col` with valid `u32` numbers.

<!-- course:exercise 60-debugging/3-parse-panic-location -->
