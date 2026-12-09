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

use anyhow::{Context, bail};

pub fn total_timeout_ms(text: &str) -> anyhow::Result<u64> {
    let mut retries_raw: Option<&str> = None;
    let mut delay_raw: Option<&str> = None;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            match key.trim() {
                "retries" => retries_raw = Some(value.trim()),
                "delay_ms" => delay_raw = Some(value.trim()),
                _ => {}
            }
        }
    }

    let retries_str = retries_raw.context("missing required key 'retries'")?;
    let delay_str = delay_raw.context("missing required key 'delay_ms'")?;

    let retries: u64 = retries_str
        .parse()
        .with_context(|| format!("failed to parse 'retries' value '{retries_str}'"))?;
    let delay_ms: u64 = delay_str
        .parse()
        .with_context(|| format!("failed to parse 'delay_ms' value '{delay_str}'"))?;

    if retries == 0 {
        bail!("retries must be at least 1");
    }

    retries
        .checked_mul(delay_ms)
        .context("total timeout overflows u64")
}
