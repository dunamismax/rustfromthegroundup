//! # Exercise 1: Run-Length Encoding Round-Trip Property
//!
//! Implement `rle_encode(input: &[u8]) -> Vec<(u8, usize)>` (collapsing each
//! consecutive run of identical bytes into `(byte, count)` with `count >= 1`)
//! and `rle_decode(runs: &[(u8, usize)]) -> Vec<u8>`. The property tests in
//! `tests/check.rs` verify `rle_decode(&rle_encode(&data)) == data` and that no
//! two adjacent runs share the same byte.

#[must_use]
pub fn rle_encode(_input: &[u8]) -> Vec<(u8, usize)> {
    todo!("group consecutive identical bytes into (byte, count) runs")
}

#[must_use]
pub fn rle_decode(_runs: &[(u8, usize)]) -> Vec<u8> {
    todo!("expand each (byte, count) run back into raw bytes")
}
