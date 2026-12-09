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
        match self {
            Self::Missing => write!(f, "port value is missing"),
            Self::Parse(err) => write!(f, "invalid port integer: {err}"),
            Self::Zero => write!(f, "port 0 is not allowed"),
        }
    }
}

impl Error for PortError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // Expose the wrapped `ParseIntError` so callers can inspect the error chain.
        match self {
            Self::Parse(err) => Some(err),
            Self::Missing | Self::Zero => None,
        }
    }
}

impl From<ParseIntError> for PortError {
    fn from(err: ParseIntError) -> Self {
        Self::Parse(err)
    }
}

pub fn parse_port(raw: Option<&str>) -> Result<u16, PortError> {
    let text = raw.map(str::trim).filter(|s| !s.is_empty());
    let Some(value) = text else {
        return Err(PortError::Missing);
    };
    let port: u16 = value.parse()?;
    if port == 0 {
        return Err(PortError::Zero);
    }
    Ok(port)
}
