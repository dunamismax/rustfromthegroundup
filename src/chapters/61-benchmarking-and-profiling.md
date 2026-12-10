# Lesson 61: Benchmarking and Profiling

> **What you'll learn:** building honest microbenchmarks with `std::time::Instant` and `std::hint::black_box`, avoiding debug-build and dead-code-elimination traps, summarizing warm-up + multi-sample runs (`min`, `median`, `p95`), reading a flamegraph from a sampling profiler, and eliminating a real O(N*M) allocation hot spot.
>
> **Before you start:** [Lesson 25: Hash Maps](25-hash-maps.md) and [Lesson 58: Memory Layout and Performance](58-memory-layout-and-performance.md).

Rule zero of performance engineering: **measure first, change one thing, and
measure again.** Guessing where a program is slow wastes time on code that
barely runs while leaving the real bottleneck untouched.

## Honest Microbenchmarks with `Instant` and `black_box`

A **microbenchmark** times one isolated function. Three traps distort naive
benchmarks:

1. **Timing a debug build.** Always pass `--release` when comparing timings
   (`cargo run --release -p l61-benchmarking-and-profiling`). Debug builds
   disable LLVM optimizations and keep overflow checks active, making loops
   10x-50x slower in ways that do not match production.
2. **Dead-code elimination.** If you ignore a benchmarked function's return
   value or pass compile-time constants, LLVM can constant-fold or delete the
   entire loop. Wrapping inputs and outputs in `std::hint::black_box` prevents
   the optimizer from eliding the work without adding unsafe code.
3. **Single-sample noise.** Run a short **warm-up** phase first, collect
   multiple samples using monotonic `Instant::now()`, and report `min`,
   `median`, and `p95` rather than a single wall-clock reading or an
   outlier-skewed mean.

## Fixing a Real Hot Spot

The lesson compares two functions that count how many whitespace-separated
tokens in a log corpus match a case-insensitive blocklist:

- **`count_blocked_naive`** scans the blocklist linearly (`O(N * M)`) and calls
  `.to_ascii_lowercase()` on both sides inside the inner loop, allocating a new
  `String` on every comparison.
- **`count_blocked_fast`** builds a lowercased `HashSet<String>` once up front
  (`O(1)` lookup) and reuses a single scratch `String` (`clear()`, `push_str`,
  `make_ascii_lowercase`) so the inner loop performs **zero** heap allocations.

Both versions are proven by unit tests to return the exact same count before we
trust the speedup numbers.

## Reading a Flamegraph

In a larger program, use a sampling **profiler** to discover which function is
the real **hot spot** before optimizing anything:

1. Keep debug symbols in optimized builds by setting `debug = true` under
   `[profile.release]` (or a dedicated `[profile.profiling]` profile inheriting
   from `release`).
2. Generate a **flamegraph** with `cargo flamegraph --bin <name>` (powered by
   `perf` on Linux and DTrace/Instruments on macOS).
3. Read **width**, not height: wide flat plateaus show where the CPU spends the
   most time (such as repeated heap allocations inside a tight loop), whereas
   tall narrow stacks are harmless deep call chains.

## Full Source

```rust,noplayground
{{#include ../../lessons/61-benchmarking-and-profiling/src/main.rs}}
```

## Run It

Run in release mode to see real timings:

```sh
cargo run --release -p l61-benchmarking-and-profiling
```

You should see output similar to (exact durations depend on your CPU):

```text
Build profile: release
Both versions agree: 400 blocked tokens found
naive (7 samples): min = ..., median = ..., p95 = ...
fast  (7 samples): min = ..., median = ..., p95 = ...
```

Run the lesson's tests with:

```sh
cargo test -p l61-benchmarking-and-profiling
```

## Check Yourself

<!-- course:quiz 61-benchmarking-and-profiling -->

## Try It Yourself

### Exercise 1: Summarize Benchmark Samples

Implement `min_and_median(samples: &[Duration]) -> Option<(Duration, Duration)>`.
Return `None` for an empty slice. Otherwise sort a copy of `samples` and
return `Some((min, median))`, where `median` is `sorted[sorted.len() / 2]`.

<!-- course:exercise 61-benchmarking-and-profiling/1-median-duration -->

### Exercise 2: Eliminate an O(N^2) Duplicate-Check Hot Spot

Implement `dedup_preserve_order<'a>(items: &[&'a str]) -> Vec<&'a str>` in
O(N) average time using a `HashSet<&'a str>` instead of scanning the output
`Vec` on every item. Keep the first occurrence of each distinct string in
its original order.

<!-- course:exercise 61-benchmarking-and-profiling/2-dedup-fast-set -->

### Exercise 3: Count Case-Insensitive Matches Without Inner Allocations

Implement `count_matching_tokens(lines: &[&str], targets: &[&str]) -> usize`
that counts how many whitespace-separated tokens across `lines` match any
entry in `targets` (ASCII case-insensitively). Pre-normalize `targets` once
into a `HashSet<String>` and reuse a single scratch `String` buffer in the
loop.

<!-- course:exercise 61-benchmarking-and-profiling/3-reuse-buffer -->
