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

const HEADER_LEN: usize = 12;

#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let lsb = (crc & 1) != 0;
            crc >>= 1;
            if lsb {
                crc ^= 0xEDB8_8320;
            }
        }
    }
    !crc
}

#[must_use]
pub fn encode_frame(key: &str, value: &str) -> Vec<u8> {
    let key_bytes = key.as_bytes();
    let val_bytes = value.as_bytes();
    let key_len = u32::try_from(key_bytes.len()).expect("key fits in u32");
    let val_len = u32::try_from(val_bytes.len()).expect("value fits in u32");

    let mut frame = Vec::with_capacity(HEADER_LEN + key_bytes.len() + val_bytes.len());
    // Reserve the 4-byte checksum slot, then fill it after writing the body.
    frame.extend_from_slice(&[0u8; 4]);
    frame.extend_from_slice(&key_len.to_le_bytes());
    frame.extend_from_slice(&val_len.to_le_bytes());
    frame.extend_from_slice(key_bytes);
    frame.extend_from_slice(val_bytes);

    let checksum = crc32(&frame[4..]);
    frame[..4].copy_from_slice(&checksum.to_le_bytes());
    frame
}

pub fn decode_frame(frame: &[u8]) -> Result<(String, String), String> {
    if frame.len() < HEADER_LEN {
        return Err("frame shorter than 12-byte header".to_string());
    }

    let stored_crc = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
    let key_len = usize::try_from(u32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]))
        .map_err(|_| "key length exceeds usize".to_string())?;
    let val_len = usize::try_from(u32::from_le_bytes([
        frame[8], frame[9], frame[10], frame[11],
    ]))
    .map_err(|_| "value length exceeds usize".to_string())?;

    // Use checked arithmetic so hostile u32::MAX lengths never overflow.
    let expected_len = HEADER_LEN
        .checked_add(key_len)
        .and_then(|n| n.checked_add(val_len))
        .ok_or_else(|| "frame length overflow".to_string())?;

    if frame.len() != expected_len {
        return Err(format!(
            "frame length mismatch: expected {expected_len}, got {}",
            frame.len()
        ));
    }

    let computed_crc = crc32(&frame[4..]);
    if computed_crc != stored_crc {
        return Err("CRC-32 mismatch".to_string());
    }

    let key_end = HEADER_LEN + key_len;
    let key = std::str::from_utf8(&frame[HEADER_LEN..key_end])
        .map_err(|_| "key is not valid UTF-8".to_string())?;
    let value = std::str::from_utf8(&frame[key_end..])
        .map_err(|_| "value is not valid UTF-8".to_string())?;

    Ok((key.to_string(), value.to_string()))
}
