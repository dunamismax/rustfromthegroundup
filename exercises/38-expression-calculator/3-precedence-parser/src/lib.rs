//! # Exercise 3: Evaluate `+` and `*` With Precedence
//!
//! Implement `eval_add_mul(input: &str) -> Result<i64, String>` that evaluates
//! non-negative integer expressions containing `+` and `*` (with optional
//! whitespace), respecting that `*` binds tighter than `+`:
//! - `"2 + 3 * 4"` -> `Ok(14)`
//! - `"2 * 3 + 4"` -> `Ok(10)`
//! - Return `Err(...)` (never panic) on empty input, trailing operators, or
//!   invalid tokens.

pub fn eval_add_mul(input: &str) -> Result<i64, String> {
    let _ = input;
    todo!()
}
