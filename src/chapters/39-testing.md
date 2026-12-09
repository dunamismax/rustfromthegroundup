# Lesson 39: Testing

> **What you'll learn:** Rust's built-in test harness -- unit tests inside `#[cfg(test)]`, integration tests in `tests/`, runnable doc tests in `///` comments, the `assert!` macro family, `#[should_panic(expected = "...")]`, `Result`-returning tests, and testing I/O cleanly with `impl BufRead` and `impl Write`.
>
> **Before you start:** [Lesson 23: Result and Errors](23-result-and-errors.md), [Lesson 27: Modules and Visibility](27-modules-and-visibility.md), and [Lesson 30: Traits](30-traits.md).

Up to now, every lesson ended with a small `#[cfg(test)] mod tests` block and a
one-line note explaining `#[test]` and `assert_eq!`. Part 5 shifts from learning
individual language features to building real, maintainable programs -- and in
Rust, automated testing is a first-class feature built directly into `rustc` and
Cargo. (If you came from the C course, compare this with
[Lesson 38 of C From The Ground Up](https://cfromthegroundup.com/lessons/38-testing):
instead of writing your own test runner and assertion macros by hand, Cargo
ships a complete test harness out of the box.)

## Three Kinds of Tests in One Command

When you run `cargo test -p l39-testing`, Cargo compiles and runs three distinct
test suites in order:

1. **Unit tests (`#[cfg(test)] mod tests`):** live inside the same source file
   as the code they check. Because `tests` is a child module, `use super::*;`
   lets unit tests call private helper functions like `apply_bonus` directly.
   The `#[cfg(test)]` attribute ensures the test module is stripped out of
   normal `cargo build` and `cargo run` binaries, costing zero runtime size.
2. **Integration tests (`tests/*.rs`):** each `.rs` file in the package's
   `tests/` directory is compiled as a separate external crate that imports your
   library crate (`use l39_testing::...;`). Integration tests can only call `pub`
   items, verifying that your public API actually works for outside callers.
3. **Doc tests (`///` code blocks):** every Rust code block inside a `///`
   documentation comment on a public item in `src/lib.rs` is compiled and
   executed by `cargo test`. If you change a function signature or behavior and
   forget to update its doc example, `cargo test` catches the mismatch
   immediately.

## Assertions, `Result` Tests, and `#[should_panic]`

Rust's standard assertion macros give detailed failure output automatically:

- `assert!(condition)` -- fails if `condition` is `false`.
- `assert_eq!(left, right)` -- fails if `left != right`, printing both values
  with `Debug`.
- `assert_ne!(left, right)` -- fails if `left == right`.

Every assertion macro also accepts an optional custom format message after its
arguments:

```rust,noplayground
assert!(
    boosted <= 100,
    "apply_bonus(95, 10) must never exceed 100, got {boosted}"
);
```

When a function returns `Result`, you can give your test itself a `Result<(), E>`
return type so `?` works cleanly inside the test body instead of cluttering it
with `.unwrap()`:

```rust,noplayground
#[test]
fn parse_valid_score_with_result_return() -> Result<(), String> {
    let entry = parse_score_line("  Grace : 88  ")?;
    assert_eq!(entry.name, "Grace");
    assert_eq!(entry.score, 88);
    Ok(())
}
```

When a function intentionally panics on a broken programmer invariant (such as
`pass_rate_percent(0, 0)`), pair `#[test]` with
`#[should_panic(expected = "...")]`. Always include `expected = "..."` so the
test passes only when the panic happens for the exact reason you intended, not
because of an accidental index-out-of-bounds bug earlier in the test.

## Testing Input-Reading Code with `impl BufRead`

Code that calls `io::stdin()` directly is awkward to test. By accepting generic
`R: BufRead` and `W: Write` parameters in `summarize_scores`, `main` passes
`stdin.lock()` and `stdout.lock()`, while tests pass a plain byte slice
(`&b"Ada: 100\nGrace: 80\n"[..]`) and a `Vec<u8>`. That lets tests verify valid
input, Windows `\r\n` line endings, malformed lines, and EOF in microseconds
with no terminal required.

## Useful `cargo test` Commands

```sh
cargo test -p l39-testing                     # run unit, integration, and doc tests
cargo test -p l39-testing parse_              # run only tests whose name contains "parse_"
cargo test -p l39-testing --doc               # run only doc tests
cargo test -p l39-testing --test integration  # run only tests/integration.rs
cargo test -p l39-testing -- --nocapture      # show println! output even for passing tests
```

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/39-testing/src/lib.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/39-testing/src/main.rs}}
```

### `tests/integration.rs`

```rust,noplayground
{{#include ../../lessons/39-testing/tests/integration.rs}}
```

## Run It

```sh
cargo run -p l39-testing
```

Type a few `Name: score` lines and press Enter on a blank line (or send EOF
with `Ctrl+D` on Linux/macOS or `Ctrl+Z` then Enter on Windows):

```text
Score Grader (enter 'Name: score' per line; blank line or EOF to finish)
Ada: 94
Ada: 94 (A)
Grace: 88
Grace: 88 (B)
bad line
Skipped line 3: expected 'Name: score'

Summary: 2 scores, average 91.0%, passed 2/2
```

Run the unit tests, integration tests, and doc tests together with:

```sh
cargo test -p l39-testing
```

## Check Yourself

<!-- course:quiz 39-testing -->

## Try It Yourself

### Exercise 1: Parse a Line Item

Implement `parse_item(line: &str) -> Result<(String, u32), String>` for
strings in the format `"item:qty"`:
- Split on the first `':'`; return `Err("missing ':' separator".into())` if
  none exists.
- Trim whitespace around both the item name and quantity.
- Return `Err("item name cannot be empty".into())` if the trimmed name is
  empty.
- Parse the quantity as `u32`; return an error if it is not a valid `u32`
  or if the quantity is `0` (`"quantity must be at least 1"`).

<!-- course:exercise 39-testing/1-parse-line-item -->

### Exercise 2: Document and Enforce an Invariant

Implement `ratio_percent(part: u32, total: u32) -> u32`:
- Panic with a message containing `"total must be positive"` when `total == 0`.
- Panic with a message containing `"part exceeds total"` when `part > total`.
- Otherwise return `(part * 100) / total` (compute in `u64` first so large
  `u32` inputs like `50_000_000` do not overflow during multiplication).

<!-- course:exercise 39-testing/2-checked-ratio -->

### Exercise 3: Testable `BufRead` Tally

Implement `tally_stream<R: BufRead>(mut reader: R) -> Result<(usize, i64), String>`:
- Read all lines until EOF (`read_line` returns `Ok(0)`).
- Ignore blank or whitespace-only lines (handle both `\n` and `\r\n`).
- Parse each non-blank line as an `i64`, counting valid numbers and summing
  them into `(count, sum)`.
- If any non-blank line fails to parse as `i64`, return an `Err` naming the
  1-based line number (for example `"line 2: invalid integer 'abc'"`).

<!-- course:exercise 39-testing/3-bufread-tally -->
