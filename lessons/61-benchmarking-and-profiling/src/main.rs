//! # Lesson 61: Benchmarking and Profiling
//!
//! Part 8: The Toolsmith Path. First published 2026-12-10.
//!
//! Intuition is notoriously bad at guessing where programs spend time. In this
//! lesson you build an honest microbenchmark harness using `Instant` and
//! `std::hint::black_box`, compute min/median/p95 statistics across multiple
//! samples after warm-up, locate and fix a real O(N*M) allocation hot spot,
//! and learn how flamegraphs reveal where CPU time actually goes.
//!
//! Run in release mode for real numbers:
//!   `cargo run --release -p l61-benchmarking-and-profiling`
//! Or quickly in debug mode:
//!   `cargo run -p l61-benchmarking-and-profiling`

use std::collections::HashSet;
use std::hint::black_box;
use std::time::{Duration, Instant};

// --- LESSON START ---

// =========================================================================
// 1. Honest MICROBENCHMARK statistics (`Instant` + `black_box`)
// =========================================================================
//
// A MICROBENCHMARK times one focused function in isolation. Three common traps
// ruin naive timing code:
//
//   1. Measuring in debug mode (`cargo run`). Always pass `--release` for real
//      numbers (`opt-level = 3`, inlining on, debug overflow checks off).
//   2. DEAD-CODE ELIMINATION: if the compiler sees that your benchmark's return
//      value is unused (or its inputs are constants), LLVM can precompute or
//      delete the entire loop! Wrapping inputs and outputs in
//      `std::hint::black_box` forces the compiler to treat them as opaque.
//   3. Single-sample noise: one OS context switch can double a wall-clock run.
//      Run a short WARM-UP phase first (to warm CPU caches and branch
//      predictors), then record multiple samples and report min, median, and
//      p95 instead of a single lucky or unlucky reading.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BenchSummary {
    samples: usize,
    min: Duration,
    median: Duration,
    p95: Duration,
}

fn summarize_samples(samples: &[Duration]) -> Option<BenchSummary> {
    if samples.is_empty() {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort();

    let n = sorted.len();
    let min = sorted[0];
    let median = sorted[n / 2];
    let p95_idx = ((n - 1) * 95) / 100;
    let p95 = sorted[p95_idx];

    Some(BenchSummary {
        samples: n,
        min,
        median,
        p95,
    })
}

fn benchmark<T, F>(warmup_runs: usize, sample_runs: usize, mut work: F) -> (T, BenchSummary)
where
    F: FnMut() -> T,
{
    for _ in 0..warmup_runs {
        black_box(work());
    }

    let mut samples = Vec::with_capacity(sample_runs);
    let mut last_result = None;
    for _ in 0..sample_runs {
        let start = Instant::now();
        let output = black_box(work());
        samples.push(start.elapsed());
        last_result = Some(output);
    }

    let summary = summarize_samples(&samples).expect("sample_runs must be at least 1");
    let result = last_result.expect("sample_runs must be at least 1");
    (result, summary)
}

// =========================================================================
// 2. A real HOT SPOT: O(N * M) scans + inner-loop allocations
// =========================================================================
//
// A HOT SPOT is a small region of code where a PROFILER shows the program
// spends most of its CPU time (visible as a wide plateau in a FLAMEGRAPH).
//
// Imagine scanning server log lines to count how many whitespace-separated
// tokens appear in a case-insensitive blocklist.
//
// `count_blocked_naive` has TWO classic hot spots:
//   - It scans `blocked` linearly (`O(M)`) for every single token (`O(N * M)`).
//   - Worse, it calls `to_ascii_lowercase()` on BOTH strings inside the inner
//     loop, allocating a brand-new `String` on the heap on every comparison!

fn count_blocked_naive(lines: &[String], blocked: &[&str]) -> usize {
    let mut hits = 0;
    for line in lines {
        for token in line.split_whitespace() {
            let lower_token = token.to_ascii_lowercase();
            for &bad in blocked {
                if lower_token == bad.to_ascii_lowercase() {
                    hits += 1;
                    break;
                }
            }
        }
    }
    hits
}

// `count_blocked_fast` fixes both hot spots while returning the exact same
// answer:
//   1. Pre-normalize `blocked` ONCE into a `HashSet<String>` (`O(1)` lookup).
//   2. Reuse ONE scratch `String` buffer (`buf.clear()`, `buf.push_str(...)`,
//      `buf.make_ascii_lowercase()`) so the inner loop performs ZERO heap
//      allocations per token.

fn count_blocked_fast(lines: &[String], blocked: &[&str]) -> usize {
    let blocked_set: HashSet<String> = blocked
        .iter()
        .map(|term| term.to_ascii_lowercase())
        .collect();

    let mut scratch = String::with_capacity(32);
    let mut hits = 0;

    for line in lines {
        for token in line.split_whitespace() {
            scratch.clear();
            scratch.push_str(token);
            scratch.make_ascii_lowercase();
            if blocked_set.contains(&scratch) {
                hits += 1;
            }
        }
    }
    hits
}

fn build_sample_corpus(line_count: usize) -> Vec<String> {
    (0..line_count)
        .map(|i| {
            format!(
                "req-{i} GET /api/v1/items status=200 WARN retry_token_{} OK TIMEOUT",
                i % 7
            )
        })
        .collect()
}

fn sample_blocklist() -> Vec<&'static str> {
    vec![
        "fatal",
        "panic",
        "corrupt",
        "denied",
        "refused",
        "expired",
        "invalid",
        "broken",
        "dropped",
        "aborted",
        "stalled",
        "deadlock",
        "overflow",
        "underflow",
        "leak",
        "fault",
        "crash",
        "throttle",
        "evicted",
        "rejected",
        "malformed",
        "mismatch",
        "missing",
        "closed",
        "reset",
        "unreach",
        "blocked",
        "banned",
        "revoked",
        "locked",
        "warn",
        "timeout",
    ]
}

// =========================================================================
// 3. Profiling with a FLAMEGRAPH
// =========================================================================
//
// Before optimizing a real application, run a sampling PROFILER to find which
// functions actually dominate CPU time:
//
//   1. Keep symbols in release builds without disabling optimizations by
//      adding `debug = true` under `[profile.release]` (or a custom
//      `[profile.profiling]` inheriting from `release`).
//   2. Capture a FLAMEGRAPH with `cargo flamegraph --bin <name>` (uses `perf`
//      on Linux and `dtrace`/Instruments on macOS).
//   3. Read width, NOT height: tall narrow towers are harmless deep call
//      chains; wide flat plateaus (like `alloc::str::to_ascii_lowercase` inside
//      `count_blocked_naive`) are the hot spots worth fixing!

fn main() {
    let profile = if cfg!(debug_assertions) {
        "debug (pass --release for accurate benchmark timings!)"
    } else {
        "release"
    };
    println!("Build profile: {profile}");

    let corpus = build_sample_corpus(200);
    let blocked = sample_blocklist();

    let (naive_hits, naive_stats) = benchmark(2, 7, || {
        count_blocked_naive(black_box(&corpus), black_box(&blocked))
    });
    let (fast_hits, fast_stats) = benchmark(2, 7, || {
        count_blocked_fast(black_box(&corpus), black_box(&blocked))
    });

    assert_eq!(naive_hits, fast_hits);
    println!("Both versions agree: {fast_hits} blocked tokens found");
    println!(
        "naive ({} samples): min = {:?}, median = {:?}, p95 = {:?}",
        naive_stats.samples, naive_stats.min, naive_stats.median, naive_stats.p95
    );
    println!(
        "fast  ({} samples): min = {:?}, median = {:?}, p95 = {:?}",
        fast_stats.samples, fast_stats.min, fast_stats.median, fast_stats.p95
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Never draw conclusions from debug timings -- always run benchmarks with
//    `cargo run --release` and check `cfg!(debug_assertions)`.
// 2. Wrap benchmark inputs and outputs in `std::hint::black_box` to defeat
//    DEAD-CODE ELIMINATION, run WARM-UP iterations first, and report median and
//    p95 across multiple samples.
// 3. Profile first with a sampling PROFILER / FLAMEGRAPH (`cargo flamegraph`,
//    with release debug symbols) and target the widest plateaus.
// 4. Always prove with tests that your optimized implementation produces the
//    exact same output as the simple reference version.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarize_samples_computes_min_median_and_p95() {
        assert_eq!(summarize_samples(&[]), None);

        let raw = [
            Duration::from_micros(50),
            Duration::from_micros(10),
            Duration::from_micros(90),
            Duration::from_micros(30),
            Duration::from_micros(20),
        ];
        let summary = summarize_samples(&raw).expect("non-empty samples");
        assert_eq!(summary.samples, 5);
        assert_eq!(summary.min, Duration::from_micros(10));
        assert_eq!(summary.median, Duration::from_micros(30));
        assert_eq!(summary.p95, Duration::from_micros(50));
    }

    #[test]
    fn fast_and_naive_counts_always_match() {
        let corpus = build_sample_corpus(25);
        let blocked = sample_blocklist();
        assert_eq!(
            count_blocked_naive(&corpus, &blocked),
            count_blocked_fast(&corpus, &blocked)
        );
        // Each line has exactly two blocked tokens: `WARN` and `TIMEOUT`.
        assert_eq!(count_blocked_fast(&corpus, &blocked), 50);
    }

    #[test]
    fn handles_empty_corpus_and_duplicate_blocklist_entries() {
        let lines = vec![String::from("WARN warn TIMEOUT")];
        let blocked = ["warn", "WARN", "timeout"];
        assert_eq!(count_blocked_naive(&lines, &blocked), 3);
        assert_eq!(count_blocked_fast(&lines, &blocked), 3);
        assert_eq!(count_blocked_fast(&[], &blocked), 0);
        assert_eq!(count_blocked_fast(&lines, &[]), 0);
    }

    #[test]
    fn benchmark_helper_runs_warmup_and_records_samples() {
        let mut calls = 0usize;
        let (result, stats) = benchmark(2, 5, || {
            calls += 1;
            calls
        });
        assert_eq!(calls, 7);
        assert_eq!(result, 7);
        assert_eq!(stats.samples, 5);
        assert!(stats.min <= stats.median);
        assert!(stats.median <= stats.p95);
    }
}
