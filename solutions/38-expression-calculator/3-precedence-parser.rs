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
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(String::from("empty expression"));
    }

    // Splitting on `+` first separates additive terms; each term is a product
    // of `*`-separated factors, naturally giving `*` higher precedence than `+`.
    let mut sum: i64 = 0;
    for term in trimmed.split('+') {
        let term = term.trim();
        if term.is_empty() {
            return Err(String::from("missing operand around '+'"));
        }
        let mut product: i64 = 1;
        for factor in term.split('*') {
            let factor = factor.trim();
            if factor.is_empty() {
                return Err(String::from("missing operand around '*'"));
            }
            let value = factor
                .parse::<i64>()
                .map_err(|e| format!("invalid number '{factor}': {e}"))?;
            product *= value;
        }
        sum += product;
    }

    Ok(sum)
}
