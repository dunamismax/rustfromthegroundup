//! # Exercise 1: Checksummed Log Frame Codec
//!
//! Implement `crc32(bytes: &[u8]) -> u32`, `encode_frame(key: &str, value: &str) -> Vec<u8>`,
//! and `decode_frame(frame: &[u8]) -> Result<(String, String), String>` for a
//! simple checksummed log frame:
//! - Layout: `[crc32: u32 LE][key_len: u32 LE][val_len: u32 LE][key UTF-8][value UTF-8]`,
//!   where `crc32` uses IEEE 802.3 (`0xEDB8_8320`) over every byte after the
//!   4-byte checksum.
//! - `decode_frame` must return `Err` on short headers, truncated payloads,
//!   length overflow, checksum mismatch, or invalid UTF-8 -- never panicking on
//!   arbitrary bytes.

pub fn crc32(_bytes: &[u8]) -> u32 {
    todo!("compute IEEE 802.3 CRC-32")
}

pub fn encode_frame(_key: &str, _value: &str) -> Vec<u8> {
    todo!("encode [crc32][key_len][val_len][key][value]")
}

pub fn decode_frame(_frame: &[u8]) -> Result<(String, String), String> {
    todo!("validate length, CRC-32, and UTF-8 without panicking")
}
