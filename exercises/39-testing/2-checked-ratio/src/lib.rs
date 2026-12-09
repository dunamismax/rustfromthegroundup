//! # Exercise 2: Document and Enforce an Invariant
//!
//! Implement `ratio_percent(part: u32, total: u32) -> u32`:
//! - Panic with a message containing `"total must be positive"` when `total == 0`.
//! - Panic with a message containing `"part exceeds total"` when `part > total`.
//! - Otherwise return `(part * 100) / total` (compute in `u64` first so large
//!   `u32` inputs like `50_000_000` do not overflow during multiplication).

pub fn ratio_percent(part: u32, total: u32) -> u32 {
    let _ = (part, total);
    todo!()
}
