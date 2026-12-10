# Lesson 63: Fuzzing and Property Tests

> **What you'll learn:** writing property-based tests on stable Rust with `proptest`, automatic shrinking of failing counterexamples, testing round-trip and error-span invariants on Lesson 45's INI parser, running coverage-guided `cargo-fuzz` (`libFuzzer`) on pinned nightly, and turning discovered edge cases into permanent regression tests.
>
> **Before you start:** [Lesson 39: Testing](39-testing.md), [Lesson 45: Parsing Text Formats](45-parsing-text-formats.md), and [Lesson 60: Debugging](60-debugging.md).

Hand-written unit tests only catch the bugs you imagined ahead of time. Parsers
and encoders that touch untrusted input face an infinite space of strange byte
sequences, escape combinations, and boundary lengths. Two automated testing
techniques cover that space systematically: **property-based testing** on
stable Rust and coverage-guided **fuzzing** on nightly.

## Property-Based Testing with `proptest` (Stable Rust)

With **`proptest`** (placed under `[dev-dependencies]` so it never bloats your
release binary; docs at [docs.rs/proptest](https://docs.rs/proptest)), you
describe *properties* that must hold across hundreds of randomly generated
inputs:

1. **No panics on arbitrary input:** `parse_ini(&input)` must return `Ok` or
   `Err` for every generated UTF-8 string `".*"`.
2. **Round-trip property:** for any generated valid `IniDoc`,
   `parse_ini(&format_ini(&doc)) == Ok(doc)`.
3. **Structured invariants:** whenever `parse_ini` returns `Err(err)`, its
   source span always has `line >= 1` and `col >= 1`.

When a property fails on a messy 50-character random string, `proptest`
performs **shrinking** -- simplifying the counterexample step by step until it
prints the smallest input that still reproduces the bug.

## Coverage-Guided Fuzzing with `cargo-fuzz` (Pinned Nightly)

While `proptest` generates structured values from strategies, **`cargo-fuzz`**
compiles a **fuzz target** with LLVM's `libFuzzer` instrumentation. As it
mutates raw byte slices `&[u8]`, it measures which code branches each input
reaches, saves interesting inputs into its **seed corpus**, and mutates them
further to reach deeper branches automatically.

Because `libFuzzer` instrumentation requires nightly compiler flags, install
`cargo-fuzz` and the course's pinned nightly toolchain once (Linux or macOS):

```sh
rustup toolchain install nightly-2026-12-06
cargo install cargo-fuzz --version 0.13.2 --locked
```

Then run 20,000 fuzzed inputs against Lesson 45's `parse_ini` (and its
round-trip invariant):

```sh
cargo xtask fuzz parse_ini
```

CI runs this exact fuzz target on Linux for a fixed number of runs on every
push. Notice how `fuzz_parse_ini_bytes` lives in `src/lib.rs` so both
`fuzz/fuzz_targets/parse_ini.rs` and our deterministic unit tests execute the
exact same checks.

## Turning Every Crash Into a Regression Test

Whenever `proptest` or `cargo-fuzz` uncovers a failing input (libFuzzer saves
crashes under `fuzz/artifacts/`), copy that exact byte sequence into
`REGRESSION_INPUTS` (or `fuzz/seeds/parse_ini/`). From that moment on, plain
`cargo test` replays it on Linux, macOS, and Windows forever.

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/63-fuzzing-and-property-tests/src/lib.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/63-fuzzing-and-property-tests/src/main.rs}}
```

### `fuzz/fuzz_targets/parse_ini.rs`

```rust,noplayground
{{#include ../../lessons/63-fuzzing-and-property-tests/fuzz/fuzz_targets/parse_ini.rs}}
```

## Run It

Run the demo binary:

```sh
cargo run -p l63-fuzzing-and-property-tests
```

You should see:

```text
Formatted INI round-trip OK: 2 section(s)
Replayed 8 regression input(s) with 0 panics
Run property tests: cargo test -p l63-fuzzing-and-property-tests
Run libFuzzer:      cargo xtask fuzz parse_ini
```

Run the `proptest` property tests and regression suite (works on Linux, macOS,
and Windows on stable Rust):

```sh
cargo test -p l63-fuzzing-and-property-tests
```

Run the coverage-guided `cargo-fuzz` target (Linux/macOS with pinned nightly):

```sh
cargo xtask fuzz parse_ini
```

## Check Yourself

<!-- course:quiz 63-fuzzing-and-property-tests -->

## Try It Yourself

### Exercise 1: Run-Length Encoding Round-Trip Property

Implement `rle_encode(input: &[u8]) -> Vec<(u8, usize)>` (collapsing each
consecutive run of identical bytes into `(byte, count)` with `count >= 1`)
and `rle_decode(runs: &[(u8, usize)]) -> Vec<u8>`. The property tests in
`tests/check.rs` verify `rle_decode(&rle_encode(&data)) == data` and that no
two adjacent runs share the same byte.

<!-- course:exercise 63-fuzzing-and-property-tests/1-rle-roundtrip -->

### Exercise 2: Quoted CSV Field Round-Trip

Implement `quote_csv_field(field: &str) -> String` (wrapping `field` in
double quotes and doubling every inner `"` into `""`) and
`unquote_csv_field(encoded: &str) -> Option<String>` (reversing the process
and returning `None` for missing outer quotes or an unescaped single `"`).

<!-- course:exercise 63-fuzzing-and-property-tests/2-escape-roundtrip -->

### Exercise 3: Panic-Free Key-Value Line Parser

Implement `parse_kv_line(line: &str) -> Option<(&str, &str)>` that splits
`line` on the first `'='`, trims whitespace from both sides, and returns
`Some((key, value))` only when `key` is non-empty and contains no
whitespace. It must never panic on any arbitrary Unicode input.

<!-- course:exercise 63-fuzzing-and-property-tests/3-panic-free-kv-parser -->
