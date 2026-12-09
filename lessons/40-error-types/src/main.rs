//! # Lesson 40: Error Types
//!
//! Part 5: Building Programs. First published 2026-12-09.
//!
//! Returning `Result<T, String>` is fine for small programs, but real libraries
//! and tools need structured errors that callers can match on and causal chains
//! that humans can debug. In this lesson you will build a custom error enum by
//! hand (`Display`, `std::error::Error`, `From`, and `Box<dyn Error>`), learn
//! how `crates.io`, `Cargo.toml`, `Cargo.lock`, and `docs.rs` work, and then
//! use the course's first external crates: `thiserror` and `anyhow`.
//!
//! Run it with: `cargo run -p l40-error-types`

// --- LESSON START ---

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

use anyhow::{Context, bail};
use thiserror::Error as ThisError;

// =========================================================================
// 1. Hand-written custom error enum: Display, std::error::Error, and From
// =========================================================================
//
// In Lesson 23 we used `Result<T, String>`. Strings are easy to print, but
// callers cannot reliably `match` on what went wrong without fragile string
// checks. A dedicated error enum makes every failure mode explicit.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManualPortError {
    Empty,
    InvalidNumber(ParseIntError),
    ZeroPort,
}

// Every error type in Rust implements `fmt::Display` for user-facing messages.
impl fmt::Display for ManualPortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "port setting is empty"),
            Self::InvalidNumber(err) => write!(f, "invalid port number: {err}"),
            Self::ZeroPort => write!(f, "port 0 must be between 1 and 65535"),
        }
    }
}

// Implementing `std::error::Error` marks `ManualPortError` as a standard Rust
// error and lets callers inspect the underlying SOURCE ERROR via `.source()`.
impl Error for ManualPortError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidNumber(err) => Some(err),
            Self::Empty | Self::ZeroPort => None,
        }
    }
}

// Implementing `From<ParseIntError>` lets the `?` operator convert a
// `ParseIntError` into `ManualPortError::InvalidNumber` automatically.
impl From<ParseIntError> for ManualPortError {
    fn from(err: ParseIntError) -> Self {
        Self::InvalidNumber(err)
    }
}

pub fn parse_port_manual(raw: &str) -> Result<u16, ManualPortError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ManualPortError::Empty);
    }
    // `?` calls `ManualPortError::from(err)` automatically on failure.
    let port: u16 = trimmed.parse()?;
    if port == 0 {
        return Err(ManualPortError::ZeroPort);
    }
    Ok(port)
}

// Walking `.source()` prints the full ERROR CHAIN from top-level failure down
// to the root cause.
pub fn format_error_chain(err: &dyn Error) -> Vec<String> {
    let mut lines = vec![err.to_string()];
    let mut current = err.source();
    while let Some(cause) = current {
        lines.push(format!("  caused by: {cause}"));
        current = cause.source();
    }
    lines
}

// =========================================================================
// 2. Box<dyn std::error::Error> for mixing different error types
// =========================================================================
//
// Sometimes a helper calls two operations with unrelated error types (say,
// `ManualPortError` and `std::fmt::Error` or `std::io::Error`). Returning
// `Box<dyn Error>` (a trait object from Lesson 31) accepts ANY type that
// implements `std::error::Error` via `?`, at the cost of erasing the concrete
// enum so callers can no longer `match` on its variants directly.

pub fn parse_port_boxed(raw: &str) -> Result<u16, Box<dyn Error>> {
    let port = parse_port_manual(raw)?;
    Ok(port)
}

// =========================================================================
// 3. External crates: crates.io, Cargo.toml, Cargo.lock, and docs.rs
// =========================================================================
//
// Parts 1-4 used only Rust's standard library (`std`). Real Rust programs also
// pull focused, well-tested libraries from CRATES.IO (https://crates.io), the
// Rust community's official package registry.
//
// - `Cargo.toml` declares the crates your package depends on under
//   `[dependencies]` (or inherits pinned versions from `[workspace.dependencies]`
//   with `thiserror.workspace = true`).
// - `Cargo.lock` is the LOCKFILE Cargo generates to record the exact version
//   and checksum of every direct and transitive dependency. Checking
//   `Cargo.lock` into Git guarantees every developer and CI runner builds the
//   exact same bytes (`cargo test --locked`).
// - DOCS.RS (https://docs.rs) automatically builds and hosts API documentation
//   for every crate published on crates.io -- for example:
//     * https://docs.rs/thiserror  (attribute reference for `#[error]` & `#[from]`)
//     * https://docs.rs/anyhow     (`Result`, `Context`, `bail!`, `format_err!`)
//
// Why use `thiserror` and `anyhow` instead of hand-writing everything?
// Writing `Display`, `Error::source`, and `From` by hand works great for one
// small enum, but quickly becomes repetitive across a real codebase.
// - `thiserror` generates those exact standard-library trait implementations at
//   compile time via a derive macro, with zero runtime overhead and NO public
//   dependency on `thiserror` in your error types.
// - `anyhow` provides a rich, ergonomic boxed error (`anyhow::Error`) with
//   `.context(...)` chains for applications and CLI tools.
//
// Rule of thumb:
//   * Use `thiserror` for LIBRARY code where callers may `match` on variants.
//   * Use `anyhow` for APPLICATION code (`main`, CLI tools, glue) where you
//     want clear human-readable context explaining what operation failed.

// =========================================================================
// 4. `thiserror`: structured library errors without boilerplate
// =========================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, PartialEq, Eq, ThisError)]
pub enum ConfigError {
    #[error("missing required key '{0}'")]
    MissingKey(String),

    #[error("invalid port '{raw}' for key '{key}'")]
    InvalidPort {
        key: String,
        raw: String,
        // `#[source]` wires `Error::source()` to return `Some(source)` automatically.
        #[source]
        source: ParseIntError,
    },

    #[error("port 0 is not allowed for key '{0}'")]
    ZeroPort(String),
}

pub fn parse_server_config(text: &str) -> Result<ServerConfig, ConfigError> {
    let mut host: Option<String> = None;
    let mut port_raw: Option<String> = None;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            match key.trim() {
                "host" => host = Some(value.trim().to_string()),
                "port" => port_raw = Some(value.trim().to_string()),
                _ => {}
            }
        }
    }

    let host = host.ok_or_else(|| ConfigError::MissingKey(String::from("host")))?;
    let raw_port = port_raw.ok_or_else(|| ConfigError::MissingKey(String::from("port")))?;

    let port: u16 = raw_port
        .parse()
        .map_err(|source| ConfigError::InvalidPort {
            key: String::from("port"),
            raw: raw_port.clone(),
            source,
        })?;

    if port == 0 {
        return Err(ConfigError::ZeroPort(String::from("port")));
    }

    Ok(ServerConfig { host, port })
}

// =========================================================================
// 5. `anyhow`: rich context chains for applications
// =========================================================================

pub fn load_named_config(label: &str, contents: &str) -> anyhow::Result<ServerConfig> {
    if label.trim().is_empty() {
        // `bail!` is shorthand for `return Err(anyhow::anyhow!(...))`.
        bail!("config label cannot be empty");
    }

    // `.with_context(...)` attaches lazy context ONLY when an `Err` occurs,
    // wrapping the underlying `ConfigError` without losing its `.source()` chain.
    let cfg = parse_server_config(contents)
        .with_context(|| format!("failed to load server config from '{label}'"))?;

    Ok(cfg)
}

fn main() {
    println!("=== 1. Manual Error enum + Display + Error + From ===");
    match parse_port_manual("8080") {
        Ok(port) => println!("manual ok: port {port}"),
        Err(err) => println!("manual err: {err}"),
    }
    if let Err(err) = parse_port_manual("not-a-number") {
        let chain = format_error_chain(&err);
        println!("manual err: {}", chain[0]);
        for line in &chain[1..] {
            println!("{line}");
        }
    }

    println!();
    println!("=== 2. Box<dyn Error> for heterogeneous errors ===");
    if let Err(err) = parse_port_boxed("0") {
        println!("boxed err: {err}");
    }

    println!();
    println!("=== 3. thiserror: typed library errors without boilerplate ===");
    let good = "host = 127.0.0.1\nport = 8080\n";
    match parse_server_config(good) {
        Ok(cfg) => println!("thiserror ok: {cfg:?}"),
        Err(err) => println!("thiserror err: {err}"),
    }
    let bad = "host = 127.0.0.1\nport = abc\n";
    if let Err(err) = parse_server_config(bad) {
        let chain = format_error_chain(&err);
        println!("thiserror err: {}", chain[0]);
        for line in &chain[1..] {
            println!("{line}");
        }
    }

    println!();
    println!("=== 4. anyhow: rich context chains for applications ===");
    let overflow = "host = 127.0.0.1\nport = 99999\n";
    if let Err(err) = load_named_config("prod.cfg", overflow) {
        // `{err:#}` formats the entire error chain on one line joined by `: `.
        println!("anyhow chain: {err:#}");
    }
}

// --- LESSON END ---
//
// KEY TAKEAWAYS:
// 1. Custom error enums with `Display`, `std::error::Error`, and `From` let
//    callers `match` on exact failure causes while keeping `?` ergonomic.
// 2. `Error::source()` links a high-level error to its underlying SOURCE ERROR,
//    forming an inspectable ERROR CHAIN.
// 3. `Box<dyn Error>` erases concrete error types so a function can propagate
//    heterogeneous errors with `?`, trading away typed matching.
// 4. External crates come from CRATES.IO, are declared in `Cargo.toml`, pinned
//    for reproducible builds in `Cargo.lock` (the LOCKFILE), and documented on
//    DOCS.RS.
// 5. Use `thiserror` in libraries (structured, matchable enums with zero
//    boilerplate) and `anyhow` in applications (`.with_context(...)` chains).

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_error_display_from_and_source() {
        assert_eq!(parse_port_manual("443"), Ok(443));
        assert_eq!(parse_port_manual("   "), Err(ManualPortError::Empty));
        assert_eq!(parse_port_manual("0"), Err(ManualPortError::ZeroPort));

        let err = parse_port_manual("xyz").expect_err("non-numeric port must fail");
        assert!(err.to_string().contains("invalid port number"));
        assert!(
            err.source().is_some(),
            "InvalidNumber must expose the underlying ParseIntError via source()"
        );
    }

    #[test]
    fn boxed_error_propagates_custom_error() {
        assert_eq!(parse_port_boxed("80").expect("valid port"), 80);
        let err = parse_port_boxed("0").expect_err("zero port must fail");
        assert!(err.to_string().contains("between 1 and 65535"));
    }

    #[test]
    fn thiserror_enum_supports_matching_and_source() {
        let cfg = parse_server_config("host = localhost\nport = 3000\n").expect("valid config");
        assert_eq!(
            cfg,
            ServerConfig {
                host: String::from("localhost"),
                port: 3000,
            }
        );

        let missing = parse_server_config("port = 3000\n").expect_err("missing host");
        assert_eq!(missing, ConfigError::MissingKey(String::from("host")));
        assert!(missing.source().is_none());

        let bad_port =
            parse_server_config("host = localhost\nport = nope\n").expect_err("non-numeric port");
        assert!(matches!(bad_port, ConfigError::InvalidPort { .. }));
        assert!(
            bad_port.source().is_some(),
            "#[source] should expose ParseIntError via Error::source()"
        );
    }

    #[test]
    fn anyhow_preserves_full_causal_chain() {
        let err = load_named_config("staging.cfg", "host = example.com\nport = 99999\n")
            .expect_err("overflow port must fail");
        let chain: Vec<String> = err.chain().map(ToString::to_string).collect();
        assert_eq!(chain.len(), 3);
        assert!(chain[0].contains("staging.cfg"));
        assert!(chain[1].contains("invalid port '99999'"));
        assert!(chain[2].contains("too large"));

        let blank_label =
            load_named_config("   ", "host = x\nport = 80\n").expect_err("blank label must bail");
        assert!(blank_label.to_string().contains("cannot be empty"));
    }
}
