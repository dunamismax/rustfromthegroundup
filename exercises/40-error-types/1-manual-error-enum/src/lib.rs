//! # Exercise 1: Hand-Written Error Enum
//!
//! Complete `PortError` and `parse_port(raw: Option<&str>) -> Result<u16, PortError>`:
//! - Implement `fmt::Display`, `std::error::Error` (returning `Some(err)` from
//!   `source()` for `PortError::Parse(err)` and `None` otherwise), and
//!   `From<ParseIntError>` for `PortError`.
//! - Return `Err(PortError::Missing)` when `raw` is `None` or trims to empty.
//! - Parse the trimmed string as `u16` using `?`.
//! - Return `Err(PortError::Zero)` if the parsed port is `0`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    Missing,
    Parse(ParseIntError),
    Zero,
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!()
    }
}

impl Error for PortError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!()
    }
}

impl From<ParseIntError> for PortError {
    fn from(err: ParseIntError) -> Self {
        let _ = err;
        todo!()
    }
}

pub fn parse_port(raw: Option<&str>) -> Result<u16, PortError> {
    let _ = raw;
    todo!()
}
