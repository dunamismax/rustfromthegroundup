//! # Exercise 2: Document and Enforce an Invariant
//!
//! Implement `ratio_percent(part: u32, total: u32) -> u32`:
//! - Panic with a message containing `"total must be positive"` when `total == 0`.
//! - Panic with a message containing `"part exceeds total"` when `part > total`.
//! - Otherwise return `(part * 100) / total` (compute in `u64` first so large
//!   `u32` inputs like `50_000_000` do not overflow during multiplication).

pub fn ratio_percent(part: u32, total: u32) -> u32 {
    assert!(total > 0, "total must be positive");
    assert!(part <= total, "part exceeds total ({part} > {total})");

    // Promote to u64 before multiplying by 100 so large u32 values never overflow.
    let pct = (u64::from(part) * 100) / u64::from(total);
    u32::try_from(pct).expect("part <= total guarantees percentage is at most 100")
}
