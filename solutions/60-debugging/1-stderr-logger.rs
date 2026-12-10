//! # Exercise 1: Filtering Diagnostic Log Lines
//!
//! Implement `write_log_line(writer: &mut impl Write, level: LogLevel, min_level: LogLevel, msg: &str) -> io::Result<bool>`.
//! If `level >= min_level`, write `"[LEVEL] {msg}\n"` (using `"DEBUG"`,
//! `"INFO"`, or `"ERROR"`) to `writer` and return `Ok(true)`. Otherwise write
//! nothing and return `Ok(false)`.

use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Error,
}

/// Writes a formatted diagnostic line when `level >= min_level`.
///
/// # Errors
///
/// Returns any I/O error produced by `writer`.
pub fn write_log_line(
    writer: &mut impl Write,
    level: LogLevel,
    min_level: LogLevel,
    msg: &str,
) -> io::Result<bool> {
    if level < min_level {
        return Ok(false);
    }

    let tag = match level {
        LogLevel::Debug => "DEBUG",
        LogLevel::Info => "INFO",
        LogLevel::Error => "ERROR",
    };
    writeln!(writer, "[{tag}] {msg}")?;
    Ok(true)
}
