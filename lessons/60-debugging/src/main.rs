//! # Lesson 60: Debugging
//!
//! Part 8: The Toolsmith Path. First published 2026-12-10.
//!
//! Every programmer writes bugs; good toolsmiths find them quickly and make
//! sure they never come back. In this lesson you learn how `dbg!` inspects
//! expressions inline on stderr without breaking data flow, how to separate
//! diagnostic logs (`stderr`) from program output (`stdout`), how to read
//! panics and `RUST_BACKTRACE=1` stack traces, how to step through code with
//! `rust-lldb` and `rust-gdb`, and how to lock every bug fix behind a
//! regression test.
//!
//! Run it with:         `cargo run -p l60-debugging`
//! With verbose trace:  `cargo run -p l60-debugging -- --verbose`

use std::backtrace::{Backtrace, BacktraceStatus};
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

// --- LESSON START ---

// =========================================================================
// 1. Logging diagnostics to STANDARD ERROR (`stderr`)
// =========================================================================
//
// Unix, macOS, and Windows give every console program two separate output
// streams:
//   - `stdout` (`println!`): the program's actual result (meant for pipes/files).
//   - STANDARD ERROR (`stderr`, `eprintln!` and `dbg!`): progress notes,
//     warnings, and diagnostic traces.
//
// Taking `impl Write` lets `main` pass `&mut io::stderr()` while unit tests
// pass `&mut Vec<u8>` to verify log formatting deterministically.

struct Logger<W: Write> {
    writer: W,
    verbose: bool,
}

impl<W: Write> Logger<W> {
    fn new(writer: W, verbose: bool) -> Self {
        Self { writer, verbose }
    }

    fn info(&mut self, msg: &str) {
        let _ = writeln!(self.writer, "[INFO] {msg}");
    }

    fn debug(&mut self, msg: &str) {
        if self.verbose {
            let _ = writeln!(self.writer, "[DEBUG] {msg}");
        }
    }
}

// =========================================================================
// 2. Inline expression inspection with `dbg!`
// =========================================================================
//
// `dbg!(expr)` prints `[file:line:col] expr = value` to `stderr` using `Debug`
// and RETURNS the value of `expr` unchanged. That gives it two superpowers:
//
//   1. You can wrap a subexpression in place (`let net = dbg!(gross - cut);`)
//      without creating extra temporary variables.
//   2. For non-`Copy` values like `String` or `Vec`, pass a reference
//      (`dbg!(&items)`) so `dbg!` does not move ownership out of your function.
//
// Because `dbg!` is meant for temporary investigation, Clippy's `dbg_macro`
// lint warns on stray `dbg!` calls in finished code. Here we use `#[expect]`
// on this single teaching helper because demonstrating `dbg!` is the point.

#[expect(
    clippy::dbg_macro,
    reason = "Lesson 60 explicitly demonstrates how dbg!() inspects intermediate values on stderr"
)]
fn discounted_total_traced(price_cents: u32, quantity: u32, discount_pct: u32) -> u32 {
    let gross = dbg!(price_cents) * dbg!(quantity);
    let savings = (gross * discount_pct) / 100;
    let total = dbg!(gross.saturating_sub(savings));
    total
}

fn discounted_total(price_cents: u32, quantity: u32, discount_pct: u32) -> u32 {
    let gross = price_cents * quantity;
    let savings = (gross * discount_pct) / 100;
    gross.saturating_sub(savings)
}

// =========================================================================
// 3. Reading panics and BACKTRACE frames (`RUST_BACKTRACE`)
// =========================================================================
//
// When a Rust program panics (for example on an out-of-bounds slice index or
// failed `assert!`), `stderr` prints:
//
//   thread 'main' panicked at lessons/60-debugging/src/main.rs:...:
//   index out of bounds: the len is 3 but the index is 5
//   note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
//
// Running with `RUST_BACKTRACE=1` prints a BACKTRACE -- the chain of active
// function call frames from `main` down to the panic site -- and
// `RUST_BACKTRACE=full` includes standard-library runtime frames too.
//
// `std::backtrace::Backtrace::force_capture()` captures a backtrace on demand
// without crashing, which is handy in custom error diagnostics.

fn capture_diagnostic_backtrace() -> (bool, usize) {
    let bt = Backtrace::force_capture();
    let captured = bt.status() == BacktraceStatus::Captured;
    let frame_lines = bt
        .to_string()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();
    (captured, frame_lines)
}

// =========================================================================
// 4. Stepping with a DEBUGGER (`rust-lldb` / `rust-gdb`) and fixing a real bug
// =========================================================================
//
// When print debugging is not enough, run your unoptimized `dev` binary (which
// already includes full debug symbols) inside a DEBUGGER:
//
//   cargo build -p l60-debugging
//   rust-lldb target/debug/l60-debugging    # macOS and Linux (LLDB)
//   rust-gdb  target/debug/l60-debugging    # Linux (GDB)
//
// Both wrappers add Rust pretty-printers for `String`, `Vec`, and `Option`.
// Five commands cover 90% of interactive debugging sessions:
//   - `b sliding_window_max` -- set a BREAKPOINT at function entry
//   - `r`                    -- run the program until the breakpoint hits
//   - `n` / `s`              -- step over (`next`) or into (`step`) a call
//   - `p window`             -- print a local variable's current value
//   - `bt`                   -- display the current call stack backtrace
//
// Consider a classic off-by-one bug in computing the maximum of every
// contiguous window of length `k`:
//   BUGGY loop bound:  `for start in 0..(values.len() - k)`
// That drops the LAST window (and underflows when `k > values.len()`!).
//
// Fix: guard `k == 0 || k > values.len()` up front, iterate inclusively with
// `0..=(values.len() - k)` (or use `values.windows(k)`), and lock the fix in
// with a permanent REGRESSION TEST below so the bug can never return.

fn sliding_window_max<W: Write>(
    values: &[i32],
    window_size: usize,
    logger: &mut Logger<W>,
) -> Vec<i32> {
    if window_size == 0 || window_size > values.len() {
        logger.debug("empty result: window_size is 0 or exceeds slice length");
        return Vec::new();
    }

    let mut maxima = Vec::with_capacity(values.len() - window_size + 1);
    for (start, window) in values.windows(window_size).enumerate() {
        let max_val = window.iter().copied().max().unwrap_or(i32::MIN);
        logger.debug(&format!(
            "window [{start}..{}] max = {max_val}",
            start + window_size
        ));
        maxima.push(max_val);
    }
    maxima
}

fn parse_verbose_flag(args: &[String]) -> Result<bool, String> {
    match args {
        [] => Ok(false),
        [flag] if flag == "--verbose" || flag == "-v" => Ok(true),
        [other, ..] => Err(format!(
            "Unknown option '{other}'. Usage: cargo run -p l60-debugging -- [--verbose]"
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let verbose = match parse_verbose_flag(&args) {
        Ok(flag) => flag,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };

    let mut logger = Logger::new(io::stderr(), verbose);
    logger.info("running lesson 60 debugging demo");

    let total = if verbose {
        discounted_total_traced(1_000, 3, 10)
    } else {
        discounted_total(1_000, 3, 10)
    };
    println!("Discounted total (cents): {total}");

    let (captured, frame_lines) = capture_diagnostic_backtrace();
    logger.debug(&format!("captured backtrace with {frame_lines} line(s)"));
    println!("Backtrace captured: {captured}");

    let readings = [3, 5, 2, 8, 4, 1];
    let maxima = sliding_window_max(&readings, 3, &mut logger);
    println!("Sliding window max (k=3): {maxima:?}");

    ExitCode::SUCCESS
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Keep program data on `stdout` (`println!`) and diagnostic traces on
//    STANDARD ERROR (`stderr`, via `eprintln!` or `dbg!`) so piping stays clean.
// 2. `dbg!(expr)` prints `[file:line:col] expr = value` to `stderr` and returns
//    the value unchanged; pass `&val` to avoid moving non-`Copy` values, and
//    remove temporary `dbg!` calls before shipping (Clippy's `dbg_macro` helps).
// 3. Run panicking programs with `RUST_BACKTRACE=1` (or `full`) to inspect the
//    call stack, and use `rust-lldb` or `rust-gdb` with breakpoints when you
//    need interactive inspection of live variables.
// 4. Every time you fix a bug, write a REGRESSION TEST that reproduces the exact
//    boundary input so the bug cannot silently return.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discounted_total_matches_with_and_without_dbg_trace() {
        assert_eq!(discounted_total(1_000, 3, 10), 2_700);
        assert_eq!(discounted_total_traced(1_000, 3, 10), 2_700);
        assert_eq!(discounted_total(500, 2, 150), 0);
    }

    #[test]
    fn logger_separates_info_and_verbose_debug_output() {
        let mut quiet_buf = Vec::new();
        {
            let mut quiet = Logger::new(&mut quiet_buf, false);
            quiet.info("started");
            quiet.debug("hidden");
        }
        let quiet_text = String::from_utf8(quiet_buf).expect("UTF-8");
        assert!(quiet_text.contains("[INFO] started"));
        assert!(!quiet_text.contains("[DEBUG] hidden"));

        let mut verbose_buf = Vec::new();
        {
            let mut verbose = Logger::new(&mut verbose_buf, true);
            verbose.info("started");
            verbose.debug("shown");
        }
        let verbose_text = String::from_utf8(verbose_buf).expect("UTF-8");
        assert!(verbose_text.contains("[INFO] started"));
        assert!(verbose_text.contains("[DEBUG] shown"));
    }

    #[test]
    fn sliding_window_max_regression_covers_last_window_and_boundaries() {
        let mut sink = Vec::new();
        let mut logger = Logger::new(&mut sink, true);

        // Regression: the final window [8, 4, 1] must be included (off-by-one bug check).
        assert_eq!(
            sliding_window_max(&[3, 5, 2, 8, 4, 1], 3, &mut logger),
            vec![5, 8, 8, 8]
        );
        // Window equal to full slice yields one maximum.
        assert_eq!(sliding_window_max(&[-5, -2, -9], 3, &mut logger), vec![-2]);
        // Window of size 0 or larger than input never underflows or panics.
        assert_eq!(
            sliding_window_max(&[1, 2], 0, &mut logger),
            Vec::<i32>::new()
        );
        assert_eq!(
            sliding_window_max(&[1, 2], 5, &mut logger),
            Vec::<i32>::new()
        );
    }

    #[test]
    fn force_captured_backtrace_reports_captured_status() {
        let (captured, lines) = capture_diagnostic_backtrace();
        assert!(captured);
        assert!(lines > 0);
    }

    #[test]
    fn parses_verbose_flag_and_rejects_unknown_options() {
        assert_eq!(parse_verbose_flag(&[]), Ok(false));
        assert_eq!(parse_verbose_flag(&[String::from("--verbose")]), Ok(true));
        assert_eq!(parse_verbose_flag(&[String::from("-v")]), Ok(true));
        assert!(parse_verbose_flag(&[String::from("--bogus")]).is_err());
    }
}
