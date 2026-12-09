//! # Exercise 1: Implementing `Default` and `Display`
//!
//! Implement `Default` and `std::fmt::Display` for `ServerConfig`:
//! - `Default::default()` returns `ServerConfig { host: String::from("127.0.0.1"), port: 8080 }`.
//! - `Display::fmt` formats as `"host:port"` (for example `"127.0.0.1:8080"`).

use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 8080,
        }
    }
}

impl fmt::Display for ServerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.host, self.port)
    }
}
