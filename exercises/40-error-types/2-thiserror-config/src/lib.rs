//! # Exercise 2: Structured Library Errors with `thiserror`
//!
//! Implement `parse_positive_setting(key: &str, raw: Option<&str>) -> Result<u32, SettingError>`:
//! - Return `SettingError::Missing(key.to_string())` when `raw` is `None` or blank.
//! - Parse the trimmed value as `u32`, mapping any `ParseIntError` into
//!   `SettingError::InvalidInt { key, source }` (with `#[source]` wired by `thiserror`).
//! - Return `SettingError::MustBePositive(key.to_string())` when the value is `0`.

use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SettingError {
    #[error("missing setting '{0}'")]
    Missing(String),
    #[error("setting '{key}' is not a valid integer")]
    InvalidInt {
        key: String,
        #[source]
        source: ParseIntError,
    },
    #[error("setting '{0}' must be greater than zero")]
    MustBePositive(String),
}

pub fn parse_positive_setting(key: &str, raw: Option<&str>) -> Result<u32, SettingError> {
    let _ = (key, raw);
    todo!()
}
