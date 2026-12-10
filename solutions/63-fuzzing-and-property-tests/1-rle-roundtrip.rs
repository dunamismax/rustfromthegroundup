//! # Exercise 1: Run-Length Encoding Round-Trip Property
//!
//! Implement `rle_encode(input: &[u8]) -> Vec<(u8, usize)>` (collapsing each
//! consecutive run of identical bytes into `(byte, count)` with `count >= 1`)
//! and `rle_decode(runs: &[(u8, usize)]) -> Vec<u8>`. The property tests in
//! `tests/check.rs` verify `rle_decode(&rle_encode(&data)) == data` and that no
//! two adjacent runs share the same byte.

#[must_use]
pub fn rle_encode(input: &[u8]) -> Vec<(u8, usize)> {
    let mut runs: Vec<(u8, usize)> = Vec::new();
    for &byte in input {
        if let Some((last_byte, count)) = runs.last_mut()
            && *last_byte == byte
        {
            *count += 1;
        } else {
            runs.push((byte, 1));
        }
    }
    runs
}

#[must_use]
pub fn rle_decode(runs: &[(u8, usize)]) -> Vec<u8> {
    let total: usize = runs.iter().map(|&(_, count)| count).sum();
    let mut out = Vec::with_capacity(total);
    for &(byte, count) in runs {
        out.extend(std::iter::repeat_n(byte, count));
    }
    out
}
