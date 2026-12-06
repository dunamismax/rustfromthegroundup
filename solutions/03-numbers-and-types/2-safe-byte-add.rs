//! # Exercise 2: Explicit Byte Overflow
//!
//! Implement `clamped_add` so adding two `u8` values stops at `255` instead of
//! overflowing, and `wrapped_add` so adding two `u8` values wraps around
//! modulo 256.

pub fn clamped_add(a: u8, b: u8) -> u8 {
    // `saturating_add` caps any overflowing sum at `u8::MAX` (255).
    a.saturating_add(b)
}

pub fn wrapped_add(a: u8, b: u8) -> u8 {
    // `wrapping_add` wraps around modulo 256 in both debug and release builds.
    a.wrapping_add(b)
}
