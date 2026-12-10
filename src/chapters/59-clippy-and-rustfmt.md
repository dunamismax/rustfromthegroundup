# Lesson 59: Clippy and rustfmt

> **What you'll learn:** treating Clippy lints as a second teacher, understanding lint levels and lint groups, configuring Clippy (`Cargo.toml` + `clippy.toml`) and `rustfmt` (`rustfmt.toml`), refactoring a messy program step by step, and scoping intentional overrides safely with `#[expect]`.
>
> **Before you start:** [Lesson 14: Slices](14-slices.md), [Lesson 15: Copy and Clone](15-copy-and-clone.md), and [Lesson 34: Iterator Adapters](34-iterator-adapters.md).

Welcome to **Part 8: The Toolsmith Path**. By now you know the core language,
standard collections, error handling, concurrency, and `unsafe`. Writing
production-grade Rust also means mastering the tools around `rustc` that catch
mistakes early, enforce consistent style, debug panics, measure speed honestly,
and hunt down edge cases automatically.

## Lints as a Second Teacher

A **lint** is a static check that flags bugs, slow patterns, or non-idiomatic
Rust even when the compiler accepts the code. Every lint has a level:

- `allow`: silent (disabled).
- `warn`: prints a warning (the default for most lints).
- `deny`: turns the lint into a hard compile error (can be overridden locally).
- `forbid`: a hard compile error that **cannot** be overridden anywhere in the
  crate (this course uses `unsafe_code = "forbid"` at the workspace root).

Clippy groups its hundreds of checks into **lint groups**: `clippy::correctness`
(deny by default), `clippy::suspicious`, `clippy::style`, `clippy::complexity`,
`clippy::perf`, and opt-in `clippy::pedantic`.

## Configuring Clippy and `rustfmt`

Three files keep an entire team or workspace consistent:

1. **`Cargo.toml` (`[workspace.lints]`):** sets lint levels once for every crate
   in the workspace (each member opts in with `[lints] workspace = true`).
2. **`clippy.toml`:** tunes thresholds such as `msrv`,
   `cognitive-complexity-threshold`, and `too-many-arguments-threshold`.
3. **`rustfmt.toml`:** configures the **formatter** (`edition`, `max_width`,
   `newline_style`, `use_field_init_shorthand`).

In CI (and before every commit), enforce both tools strictly:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

For safe mechanical rewrites, `cargo clippy --fix` can even apply suggestions
automatically while you review the diff.

## Fixing a Messy Program Step by Step

The lesson walks through four concrete refactors driven directly by Clippy:

- **`clippy::ptr_arg`, `trivially_copy_pass_by_ref`, `needless_range_loop`, and `needless_return`:**
  replacing `fn count_high_priority(tasks: &Vec<Task>, min_severity: &u8)` and a
  manual `0..tasks.len()` loop with `&[Task]`, `u8` by value, and an iterator
  chain.
- **`clippy::cloned_instead_of_copied`:** using `.copied()` instead of
  `.cloned()` on `Copy` elements (`&u32`).
- **`clippy::manual_map` and `clippy::len_zero`:** replacing nested `match` and
  `label.len() == 0` with `.map(...).filter(|label| !label.is_empty())`.
- **`clippy::uninlined_format_args` and `clippy::match_bool`:** using
  `format!("Audit status: {status} ({count} tasks checked)")` and `if`/`else`.

## Scoped Overrides: `#[expect]` vs `#[allow]`

When a single small item genuinely needs to override a lint, prefer Rust's
**expect attribute** (`#[expect(clippy::..., reason = "...")]`) over
`#[allow(...)]`. Unlike `#[allow]`, `#[expect]` warns you automatically if a
future refactor removes the trigger, so stale lint suppressions never accumulate.

## Full Source

```rust,noplayground
{{#include ../../lessons/59-clippy-and-rustfmt/src/main.rs}}
```

## Run It

```sh
cargo run -p l59-clippy-and-rustfmt
```

You should see:

```text
High-priority tasks (severity >= 3): 2
Total estimated hours: 11
Top label: deploy-docs
Audit status: READY (3 tasks checked)
Expect demo (enabled=true): ACTIVE
```

Run Clippy and the lesson's tests with:

```sh
cargo clippy -p l59-clippy-and-rustfmt --all-targets -- -D warnings
cargo test -p l59-clippy-and-rustfmt
```

## Check Yourself

<!-- course:quiz 59-clippy-and-rustfmt -->

## Try It Yourself

### Exercise 1: Idiomatic Slice Statistics

Implement `sum_positive_evens` and `has_any_negative` on `&[i32]` without
manual index loops, redundant `.cloned()`, or `&Vec<i32>` parameters.
`sum_positive_evens` returns the sum of all strictly positive even values
(`n > 0 && n % 2 == 0`); `has_any_negative` returns `true` if any element
is less than `0`.

<!-- course:exercise 59-clippy-and-rustfmt/1-idiomatic-slice-stats -->

### Exercise 2: Clean Option Pipeline

Implement `parse_positive_port` using `Option` combinators instead of
nested `match` blocks: trim `raw`, parse it as a `u16`, and return
`Some(port)` only when `port > 0` (otherwise `None`).

<!-- course:exercise 59-clippy-and-rustfmt/2-clean-option-pipeline -->

### Exercise 3: Lint-Free Score Summary

Implement `format_score_summary(name: &str, scores: &[u32]) -> String` so
it passes Clippy with `-D warnings`:
- If `scores.is_empty()`, return `"{name}: no scores"`.
- Otherwise compute the integer sum and average (`sum / len`), and return
  `"{name}: {count} scores (sum={sum}, avg={avg})"`.

<!-- course:exercise 59-clippy-and-rustfmt/3-lint-free-summary -->
