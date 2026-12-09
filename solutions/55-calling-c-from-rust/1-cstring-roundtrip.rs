//! # Exercise 1: `CString` and `CStr` Conversion
//!
//! Implement `encode_c_bytes` using `std::ffi::CString::new` so it returns the
//! NUL-terminated byte vector (`into_bytes_with_nul`) or an `Err` when `text`
//! contains an interior `\0` byte. Then implement `decode_first_c_str` using
//! `std::ffi::CStr::from_bytes_until_nul` so it reads up to the first `\0`
//! byte and returns the decoded UTF-8 `String` (or an `Err` if no `\0` exists
//! or the bytes before `\0` are not valid UTF-8).

use std::ffi::{CStr, CString};

/// Encodes `text` as NUL-terminated C bytes, rejecting interior `\0` bytes.
pub fn encode_c_bytes(text: &str) -> Result<Vec<u8>, String> {
    // `CString::new` rejects any interior NUL byte and appends the trailing `\0`.
    let c_string = CString::new(text).map_err(|e| format!("invalid C string: {e}"))?;
    Ok(c_string.into_bytes_with_nul())
}

/// Decodes the first NUL-terminated UTF-8 C string in `bytes`.
pub fn decode_first_c_str(bytes: &[u8]) -> Result<String, String> {
    // `from_bytes_until_nul` scans safely for the first `\0` byte and ignores
    // any trailing padding bytes after it (common in fixed-size C buffers).
    let c_str = CStr::from_bytes_until_nul(bytes).map_err(|e| format!("missing NUL byte: {e}"))?;
    let text = c_str
        .to_str()
        .map_err(|e| format!("C string is not valid UTF-8: {e}"))?;
    Ok(text.to_string())
}
