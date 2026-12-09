//! # Exercise 1: Parsing and Validating With `Result` and `?`
//!
//! Implement two functions that never panic on bad input:
//! - `parse_port(text: &str) -> Result<u16, String>`: trim `text` and parse it
//!   as a `u16`. Return `Err` if parsing fails or if the port is `0`.
//! - `parse_host_port(spec: &str) -> Result<(String, u16), String>`: split
//!   `spec` on `':'` (`split_once(':')`), reject a missing `':'` or empty
//!   trimmed host with `Err`, and parse the port by calling `parse_port(...)?`.

pub fn parse_port(text: &str) -> Result<u16, String> {
    let trimmed = text.trim();
    let port = match trimmed.parse::<u16>() {
        Ok(n) => n,
        Err(_) => return Err(format!("invalid port: '{trimmed}'")),
    };
    if port == 0 {
        return Err(String::from("port 0 is reserved"));
    }
    Ok(port)
}

pub fn parse_host_port(spec: &str) -> Result<(String, u16), String> {
    let Some((raw_host, raw_port)) = spec.split_once(':') else {
        return Err(String::from("expected 'host:port'"));
    };
    let host = raw_host.trim();
    if host.is_empty() {
        return Err(String::from("host cannot be empty"));
    }
    // Propagate any error from `parse_port` straight back to the caller.
    let port = parse_port(raw_port)?;
    Ok((String::from(host), port))
}
