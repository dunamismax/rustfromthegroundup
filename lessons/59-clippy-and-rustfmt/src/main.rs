//! # Lesson 59: Clippy and rustfmt
//!
//! Part 8: The Toolsmith Path. First published 2026-12-10.
//!
//! Rust ships with two built-in companions that turn good code into idiomatic
//! Rust: `clippy` (an automated linter with hundreds of rules that teach better
//! patterns) and `rustfmt` (a consistent code formatter). In this lesson you
//! learn how lint groups and config files work, walk through refactoring a
//! messy program step by step using Clippy's advice, and see how `#[expect]`
//! safely documents rare, intentional lint overrides.
//!
//! Run it with: `cargo run -p l59-clippy-and-rustfmt`

// --- LESSON START ---

// A LINT is a static check that flags suspicious, slow, or non-idiomatic code
// even when that code is technically valid Rust. Every lint has a level:
//
//   - `allow`  -- silent (off)
//   - `warn`   -- prints a warning (the default for most lints)
//   - `deny`   -- turns the lint into a compile error (can be overridden locally)
//   - `forbid` -- compile error that CANNOT be overridden anywhere in the crate
//
// Clippy organizes its checks into LINT GROUPS:
//
//   - `clippy::correctness` (deny by default) -- outright bugs
//   - `clippy::suspicious`  (warn)            -- code that is probably wrong
//   - `clippy::style`       (warn)            -- non-idiomatic syntax
//   - `clippy::complexity`  (warn)            -- needlessly complicated logic
//   - `clippy::perf`        (warn)            -- avoidable runtime slowdowns
//   - `clippy::pedantic`    (allow)           -- stricter habits, opt-in
//
// Configure lints across a workspace in `Cargo.toml` under `[workspace.lints]`
// (as this repository does), tune thresholds like `cognitive-complexity-threshold`
// and `msrv` in `clippy.toml`, and configure the FORMATTER (`rustfmt`) in
// `rustfmt.toml` (`edition`, `max_width`, `newline_style`).
//
// In CI and before every commit, run both tools strictly:
//   cargo fmt --all --check
//   cargo clippy --workspace --all-targets -- -D warnings

#[derive(Debug, Clone, PartialEq, Eq)]
struct Task {
    label: String,
    severity: u8,
    hours: u32,
}

// =========================================================================
// Refactor 1: `&Vec<T>` -> `&[T]` (`clippy::ptr_arg`) and
//             indexed loop -> slice iterator (`clippy::needless_range_loop`)
// =========================================================================
//
// MESSY BEFORE:
//   fn count_high_priority(tasks: &Vec<Task>, min_severity: &u8) -> usize {
//       let mut count = 0;
//       for i in 0..tasks.len() {
//           if tasks[i].severity >= *min_severity {
//               count += 1;
//           }
//       }
//       return count;
//   }
//
// Clippy flags FOUR improvements on that 8-line function:
//   1. `clippy::ptr_arg`: take `&[Task]` so arrays, slices, and `Vec` all work.
//   2. `clippy::trivially_copy_pass_by_ref`: pass `u8` by value, not `&u8`.
//   3. `clippy::needless_range_loop`: iterate directly instead of `0..tasks.len()`.
//   4. `clippy::needless_return`: drop the trailing `return` keyword.

fn count_high_priority(tasks: &[Task], min_severity: u8) -> usize {
    tasks
        .iter()
        .filter(|task| task.severity >= min_severity)
        .count()
}

// =========================================================================
// Refactor 2: `.cloned()` -> `.copied()` (`clippy::cloned_instead_of_copied`)
//             and redundant closure (`clippy::redundant_closure`)
// =========================================================================
//
// MESSY BEFORE:
//   fn total_hours(hours: &[u32]) -> u32 {
//       hours.iter().cloned().sum()
//   }
//
// For `Copy` types like `u32`, `.copied()` signals immediately that each item
// is a cheap bitwise copy rather than an arbitrary `.clone()`.

fn total_hours(hours: &[u32]) -> u32 {
    hours.iter().copied().sum()
}

// =========================================================================
// Refactor 3: Manual `match` -> `Option::map` (`clippy::manual_map`) and
//             `len() == 0` -> `is_empty()` (`clippy::len_zero`)
// =========================================================================
//
// MESSY BEFORE:
//   fn first_non_empty_label(tasks: &[Task]) -> Option<String> {
//       match tasks.first() {
//           Some(task) => {
//               if task.label.len() == 0 {
//                   None
//               } else {
//                   Some(task.label.trim().to_string())
//               }
//           }
//           None => None,
//       }
//   }
//
// Replacing `len() == 0` with `is_empty()` and chaining `filter`/`map` reads
// top-to-bottom without nested `match` boilerplate.

fn first_non_empty_label(tasks: &[Task]) -> Option<&str> {
    tasks
        .first()
        .map(|task| task.label.trim())
        .filter(|label| !label.is_empty())
}

// =========================================================================
// Refactor 4: Inline format args (`clippy::uninlined_format_args`) and
//             `if`/`else` instead of `match` on `bool` (`clippy::match_bool`)
// =========================================================================
//
// MESSY BEFORE:
//   let status = match ready {
//       true => "READY",
//       false => "BLOCKED",
//   };
//   format!("Audit status: {} ({} tasks checked)", status, count)
//
// Inline format arguments (`{status}`, `{count}`) keep the variable name right
// where it appears in the string, and `if ready { ... } else { ... }` is
// cleaner than matching on a `bool`.

fn format_audit_status(ready: bool, count: usize) -> String {
    let status = if ready { "READY" } else { "BLOCKED" };
    format!("Audit status: {status} ({count} tasks checked)")
}

// =========================================================================
// 5. Intentional narrow overrides: `#[expect]` vs `#[allow]`
// =========================================================================
//
// Occasionally a lint does not fit a specific 3-line helper. Prefer Rust's
// EXPECT ATTRIBUTE (`#[expect(..., reason = "...")]`) over `#[allow(...)]`:
//
//   - `#[allow(...)]` silently stays forever even after you refactor the code
//     and the lint no longer triggers.
//   - `#[expect(...)]` verifies that the lint *actually* triggered here; if a
//     future edit removes the trigger, the compiler warns you to delete the
//     stale attribute!

#[expect(
    clippy::match_bool,
    reason = "Lesson 59 intentionally demonstrates how #[expect] scopes and documents a lint override"
)]
fn status_badge(enabled: bool) -> &'static str {
    match enabled {
        true => "ACTIVE",
        false => "PAUSED",
    }
}

fn main() {
    let tasks = [
        Task {
            label: String::from("  deploy-docs  "),
            severity: 4,
            hours: 3,
        },
        Task {
            label: String::from("audit-logs"),
            severity: 3,
            hours: 5,
        },
        Task {
            label: String::from("tidy-readme"),
            severity: 1,
            hours: 3,
        },
    ];

    let high = count_high_priority(&tasks, 3);
    let hour_list: Vec<u32> = tasks.iter().map(|t| t.hours).collect();
    let hours = total_hours(&hour_list);
    let top_label = first_non_empty_label(&tasks).unwrap_or("(none)");
    let summary = format_audit_status(high > 0, tasks.len());
    let badge = status_badge(true);

    println!("High-priority tasks (severity >= 3): {high}");
    println!("Total estimated hours: {hours}");
    println!("Top label: {top_label}");
    println!("{summary}");
    println!("Expect demo (enabled=true): {badge}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Treat Clippy as an interactive Rust teacher: its warnings explain *why*
//    an idiom (like `&[T]` over `&Vec<T>` or `.copied()` over `.cloned()`) is
//    cleaner, faster, or more flexible.
// 2. Configure workspace lints centrally in `Cargo.toml` (`[workspace.lints]`),
//    Clippy thresholds in `clippy.toml`, and formatting rules in `rustfmt.toml`.
// 3. Enforce `cargo fmt --all --check` and `cargo clippy --all-targets -- -D warnings`
//    in CI so style debates disappear and regressions never slip in.
// 4. When a single item genuinely needs a lint override, use
//    `#[expect(clippy::..., reason = "...")]` instead of `#[allow(...)]` so
//    stale suppressions are caught automatically.

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tasks() -> Vec<Task> {
        vec![
            Task {
                label: String::from("  deploy-docs "),
                severity: 4,
                hours: 3,
            },
            Task {
                label: String::from("audit-logs"),
                severity: 3,
                hours: 5,
            },
            Task {
                label: String::from("tidy-readme"),
                severity: 1,
                hours: 3,
            },
        ]
    }

    #[test]
    fn counts_high_priority_tasks_from_slice_or_vec() {
        let tasks = sample_tasks();
        assert_eq!(count_high_priority(&tasks, 3), 2);
        assert_eq!(count_high_priority(&tasks[1..], 3), 1);
        assert_eq!(count_high_priority(&[], 1), 0);
    }

    #[test]
    fn sums_hours_using_copied_iterator() {
        assert_eq!(total_hours(&[3, 5, 3]), 11);
        assert_eq!(total_hours(&[]), 0);
    }

    #[test]
    fn finds_first_non_empty_trimmed_label() {
        let tasks = sample_tasks();
        assert_eq!(first_non_empty_label(&tasks), Some("deploy-docs"));

        let blank_first = [Task {
            label: String::from("   "),
            severity: 2,
            hours: 1,
        }];
        assert_eq!(first_non_empty_label(&blank_first), None);
        assert_eq!(first_non_empty_label(&[]), None);
    }

    #[test]
    fn formats_audit_status_and_expect_badge() {
        assert_eq!(
            format_audit_status(true, 3),
            "Audit status: READY (3 tasks checked)"
        );
        assert_eq!(
            format_audit_status(false, 0),
            "Audit status: BLOCKED (0 tasks checked)"
        );
        assert_eq!(status_badge(true), "ACTIVE");
        assert_eq!(status_badge(false), "PAUSED");
    }
}
