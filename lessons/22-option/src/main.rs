//! # Lesson 22: `Option`
//!
//! Part 3: Modeling Data. First published 2026-12-09.
//!
//! Why Rust has no `null`, representing absent values with `Option<T>`,
//! extracting values cleanly with `match`, `if let`, and `let ... else`,
//! why bare `unwrap()` is dangerous, and transforming optional values with
//! `map` and `unwrap_or`.
//!
//! Run it with: `cargo run -p l22-option`

// --- LESSON START ---

// --- Part 1: Why Rust Has No `null` ---
//
// Many languages allow any reference or pointer to be `null`, meaning "nothing
// is here." If you forget to check for `null` before reading the value, the
// program crashes at runtime.
//
// Rust has NO `null`. Instead, the standard library defines the OPTION enum
// (included automatically in every file -- no `use` line needed):
//
//   enum Option<T> {
//       Some(T),
//       None,
//   }
//
// (The `<T>` is a placeholder for any type, such as `Option<u32>` or
// `Option<&str>`; Lesson 29 teaches generics in full.)
//
// Because `u32` and `Option<u32>` are DIFFERENT types, the compiler guarantees
// that a plain `u32` is never missing, and forces you to handle `None` before
// using the inner value of an `Option<u32>`.

// Returning `Option<u32>` makes "maybe not found" part of the function's type.
fn find_score(records: &[(&str, u32)], name: &str) -> Option<u32> {
    for &(student, score) in records {
        if student == name {
            return Some(score);
        }
    }
    None
}

// Division by zero has no valid integer answer, so returning `Option<i32>`
// avoids panicking on `denominator == 0`.
fn safe_divide(numerator: i32, denominator: i32) -> Option<i32> {
    if denominator == 0 {
        None
    } else {
        Some(numerator / denominator)
    }
}

// --- Part 2: `match`, `if let`, and `let ... else` ---
//
// You can always inspect an `Option` with `match`:
fn describe_division(numerator: i32, denominator: i32) -> String {
    match safe_divide(numerator, denominator) {
        Some(quotient) => format!("{numerator} / {denominator} = {quotient}"),
        None => format!("{numerator} / {denominator} = cannot divide by zero"),
    }
}

// When you want the inner value to stay bound in the CURRENT scope and return
// early if it is `None`, use LET-ELSE (`let Some(x) = ... else { ... };`).
// The `else` block MUST diverge (e.g. `return`, `break`, or `continue`).
fn format_grade_report(records: &[(&str, u32)], name: &str) -> String {
    let Some(score) = find_score(records, name) else {
        return format!("Grade for {name}: no record found");
    };
    format!("Grade for {name}: {score}/100")
}

// --- Part 3: `map`, `unwrap_or`, and the Danger of `unwrap()` ---
//
// Calling `maybe_score.unwrap()` pulls out the inner value if it is `Some`,
// OR PANICS and aborts the program if it is `None`!
//
// Avoid bare `unwrap()` whenever `None` is a realistic outcome (like missing
// user input or a lookup miss). When you genuinely know an invariant makes
// `None` impossible, prefer `expect("why this cannot be None")` so any bug
// prints an explanation.
//
// Even better, use combinator methods that NEVER panic:
// - `.map(func)` transforms the value inside `Some(v)` into `Some(func(v))`
//   and leaves `None` untouched.
// - `.unwrap_or(default)` returns the inner value on `Some`, or `default` on
//   `None`.
fn add_five(score: u32) -> u32 {
    score + 5
}

fn score_with_bonus_or_baseline(records: &[(&str, u32)], name: &str, baseline: u32) -> u32 {
    find_score(records, name).map(add_five).unwrap_or(baseline)
}

fn main() {
    let records = [("alice", 92_u32), ("ben", 78_u32)];

    let alice_score = find_score(&records, "alice");
    let zoe_score = find_score(&records, "zoe");
    println!("Lookup 'alice': {alice_score:?}");
    println!("Lookup 'zoe': {zoe_score:?}");

    println!("{}", describe_division(10, 2));
    println!("{}", describe_division(10, 0));

    // IF LET runs a block only when a single pattern matches, saving you from
    // writing an empty `None => {}` arm in a `match`.
    if let Some(score) = alice_score {
        println!("if let found alice's score: {score}");
    }

    // `let ... else` keeps the happy path unindented.
    println!("{}", format_grade_report(&records, "alice"));
    println!("{}", format_grade_report(&records, "zoe"));

    // `map` + `unwrap_or` transforms `Some` or falls back on `None` with zero panics.
    println!(
        "Bonus score (alice): {}",
        score_with_bonus_or_baseline(&records, "alice", 50)
    );
    println!(
        "Bonus score (zoe): {}",
        score_with_bonus_or_baseline(&records, "zoe", 50)
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Rust has no `null`; a value that might be absent has type `Option<T>`
//   (`Some(T)` or `None`), so the compiler forces you to handle absence.
// - Use `match` for full branching, `if let` when you only care about one
//   variant, and `let Some(x) = ... else { return ...; };` for early returns.
// - `unwrap()` panics on `None`; reserve `expect("reason")` for guaranteed
//   invariants, and prefer `unwrap_or` or pattern matching everywhere else.
// - `map` transforms a `Some` value while leaving `None` as `None`.

// Automated tests (`cargo test -p l22-option`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        describe_division, find_score, format_grade_report, safe_divide,
        score_with_bonus_or_baseline,
    };

    #[test]
    fn find_score_returns_some_or_none() {
        let records = [("ada", 100_u32), ("kai", 81_u32)];
        assert_eq!(find_score(&records, "ada"), Some(100));
        assert_eq!(find_score(&records, "missing"), None);
    }

    #[test]
    fn safe_divide_avoids_zero_division_panic() {
        assert_eq!(safe_divide(20, 4), Some(5));
        assert_eq!(safe_divide(20, 0), None);
        assert_eq!(describe_division(9, 3), "9 / 3 = 3");
        assert_eq!(describe_division(9, 0), "9 / 0 = cannot divide by zero");
    }

    #[test]
    fn let_else_and_map_unwrap_or_handle_both_variants() {
        let records = [("ada", 80_u32)];
        assert_eq!(
            format_grade_report(&records, "ada"),
            "Grade for ada: 80/100"
        );
        assert_eq!(
            format_grade_report(&records, "leo"),
            "Grade for leo: no record found"
        );
        assert_eq!(score_with_bonus_or_baseline(&records, "ada", 40), 85);
        assert_eq!(score_with_bonus_or_baseline(&records, "leo", 40), 40);
    }
}
