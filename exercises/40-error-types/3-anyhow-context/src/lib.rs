//! # Exercise 3: Application Context Chains with `anyhow`
//!
//! Implement `total_timeout_ms(text: &str) -> anyhow::Result<u64>`:
//! - Read `retries=<u64>` and `delay_ms=<u64>` lines from `text` (ignoring
//!   blank lines and `#` comments).
//! - If either key is missing, fail with a clear message naming the missing key
//!   (using `anyhow::Context::context` on `Option`).
//! - Parse each value as `u64`, attaching `.with_context(...)` naming the key
//!   when parsing fails.
//! - If `retries == 0`, fail using `anyhow::bail!("retries must be at least 1")`.
//! - Return `retries.checked_mul(delay_ms)` with a clear error on overflow.

pub fn total_timeout_ms(text: &str) -> anyhow::Result<u64> {
    let _ = text;
    todo!()
}
