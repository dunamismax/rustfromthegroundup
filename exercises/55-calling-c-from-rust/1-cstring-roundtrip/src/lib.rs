//! # Exercise 1: `CString` and `CStr` Conversion
//!
//! Implement `encode_c_bytes` using `std::ffi::CString::new` so it returns the
//! NUL-terminated byte vector (`into_bytes_with_nul`) or an `Err` when `text`
//! contains an interior `\0` byte. Then implement `decode_first_c_str` using
//! `std::ffi::CStr::from_bytes_until_nul` so it reads up to the first `\0`
//! byte and returns the decoded UTF-8 `String` (or an `Err` if no `\0` exists
//! or the bytes before `\0` are not valid UTF-8).

/// Encodes `text` as NUL-terminated C bytes, rejecting interior `\0` bytes.
pub fn encode_c_bytes(_text: &str) -> Result<Vec<u8>, String> {
    todo!("use CString::new and into_bytes_with_nul")
}

/// Decodes the first NUL-terminated UTF-8 C string in `bytes`.
pub fn decode_first_c_str(_bytes: &[u8]) -> Result<String, String> {
    todo!("use CStr::from_bytes_until_nul and to_str")
}
