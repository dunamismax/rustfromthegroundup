//! Line-based TCP wire protocol shared by the server and CLI client.
//!
//! Every request and response is a single UTF-8 line terminated by `\n` (with
//! optional `\r\n` tolerated on input so Windows clients and `telnet` work
//! out of the box):
//!
//! ```text
//! Client -> Server                Server -> Client
//! ------------------------------  -----------------------------------------
//! PING                            PONG
//! SET <key> <value>               OK | ERR <reason>
//! GET <key>                       VALUE <value> | NOT_FOUND | ERR <reason>
//! DEL <key>                       DELETED | NOT_FOUND | ERR <reason>
//! COMPACT                         COMPACTED <before> <after> <live_keys>
//! STATS                           STATS keys=<n> bytes=<b>
//! QUIT                            BYE
//! ```

use crate::log::{validate_key, validate_value};

/// Maximum wire line size in bytes (65,536 bytes) to guard against unbounded reads.
pub const MAX_LINE_BYTES: usize = 64 * 1024;

/// A parsed client command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Health check.
    Ping,
    /// Fetch a value by key.
    Get { key: String },
    /// Insert or update a key-value pair.
    Set { key: String, value: String },
    /// Delete a key if present.
    Del { key: String },
    /// Compact the underlying append-only log.
    Compact,
    /// Query live key count and log file size.
    Stats,
    /// Close the connection politely.
    Quit,
}

/// A parsed server response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response {
    /// Reply to `PING`.
    Pong,
    /// Reply to a successful `SET`.
    Ok,
    /// Reply to a `GET` hit.
    Value(String),
    /// Reply to a `DEL` that removed an existing key.
    Deleted,
    /// Reply to `GET` or `DEL` when the key does not exist.
    NotFound,
    /// Reply to `COMPACT`.
    Compacted {
        before_bytes: u64,
        after_bytes: u64,
        live_keys: usize,
    },
    /// Reply to `STATS`.
    Stats { live_keys: usize, log_bytes: u64 },
    /// Reply to `QUIT`.
    Bye,
    /// Error message for malformed commands or storage failures.
    Err(String),
}

/// Parses one raw protocol line (with or without trailing `\r\n`) into a `Request`.
pub fn parse_request(raw: &str) -> Result<Request, String> {
    let line = raw.trim_end_matches(['\r', '\n']);
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
        return Err("empty command".to_string());
    }

    let (cmd, rest) = match trimmed.split_once(' ') {
        Some((head, tail)) => (head, Some(tail)),
        None => (trimmed, None),
    };

    match cmd.to_ascii_uppercase().as_str() {
        "PING" => {
            if rest.is_some_and(|r| !r.trim().is_empty()) {
                return Err("PING takes no arguments".to_string());
            }
            Ok(Request::Ping)
        }
        "COMPACT" => {
            if rest.is_some_and(|r| !r.trim().is_empty()) {
                return Err("COMPACT takes no arguments".to_string());
            }
            Ok(Request::Compact)
        }
        "STATS" => {
            if rest.is_some_and(|r| !r.trim().is_empty()) {
                return Err("STATS takes no arguments".to_string());
            }
            Ok(Request::Stats)
        }
        "QUIT" => {
            if rest.is_some_and(|r| !r.trim().is_empty()) {
                return Err("QUIT takes no arguments".to_string());
            }
            Ok(Request::Quit)
        }
        "GET" => {
            let key = parse_single_key("GET", rest)?;
            Ok(Request::Get { key })
        }
        "DEL" => {
            let key = parse_single_key("DEL", rest)?;
            Ok(Request::Del { key })
        }
        "SET" => {
            let Some(args) = rest else {
                return Err("usage: SET <key> <value>".to_string());
            };
            let Some((key, value)) = args.split_once(' ') else {
                return Err("usage: SET <key> <value>".to_string());
            };
            validate_key(key).map_err(|e| e.to_string())?;
            validate_value(value).map_err(|e| e.to_string())?;
            Ok(Request::Set {
                key: key.to_string(),
                value: value.to_string(),
            })
        }
        other => Err(format!("unknown command '{other}'")),
    }
}

fn parse_single_key(verb: &str, rest: Option<&str>) -> Result<String, String> {
    let Some(arg) = rest else {
        return Err(format!("usage: {verb} <key>"));
    };
    let key = arg.trim();
    if key.is_empty() || key.contains(' ') {
        return Err(format!("usage: {verb} <key>"));
    }
    validate_key(key).map_err(|e| e.to_string())?;
    Ok(key.to_string())
}

/// Serializes a `Request` as a single wire line (without trailing `\n`).
#[must_use]
pub fn format_request(req: &Request) -> String {
    match req {
        Request::Ping => "PING".to_string(),
        Request::Get { key } => format!("GET {key}"),
        Request::Set { key, value } => format!("SET {key} {value}"),
        Request::Del { key } => format!("DEL {key}"),
        Request::Compact => "COMPACT".to_string(),
        Request::Stats => "STATS".to_string(),
        Request::Quit => "QUIT".to_string(),
    }
}

/// Serializes a `Response` as a single wire line (without trailing `\n`).
#[must_use]
pub fn format_response(resp: &Response) -> String {
    match resp {
        Response::Pong => "PONG".to_string(),
        Response::Ok => "OK".to_string(),
        Response::Value(val) => format!("VALUE {val}"),
        Response::Deleted => "DELETED".to_string(),
        Response::NotFound => "NOT_FOUND".to_string(),
        Response::Compacted {
            before_bytes,
            after_bytes,
            live_keys,
        } => format!("COMPACTED {before_bytes} {after_bytes} {live_keys}"),
        Response::Stats {
            live_keys,
            log_bytes,
        } => format!("STATS keys={live_keys} bytes={log_bytes}"),
        Response::Bye => "BYE".to_string(),
        Response::Err(msg) => {
            let clean = msg.replace(['\r', '\n'], " ");
            format!("ERR {clean}")
        }
    }
}

/// Parses one response line from the server into a structured `Response`.
pub fn parse_response(raw: &str) -> Result<Response, String> {
    let line = raw.trim_end_matches(['\r', '\n']);
    match line {
        "PONG" => Ok(Response::Pong),
        "OK" => Ok(Response::Ok),
        "DELETED" => Ok(Response::Deleted),
        "NOT_FOUND" => Ok(Response::NotFound),
        "BYE" => Ok(Response::Bye),
        _ => {
            if let Some(val) = line.strip_prefix("VALUE ") {
                return Ok(Response::Value(val.to_string()));
            }
            if let Some(msg) = line.strip_prefix("ERR ") {
                return Ok(Response::Err(msg.to_string()));
            }
            if let Some(rest) = line.strip_prefix("COMPACTED ") {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if parts.len() != 3 {
                    return Err(format!("malformed COMPACTED response: '{line}'"));
                }
                let before_bytes = parts[0]
                    .parse::<u64>()
                    .map_err(|e| format!("invalid before_bytes: {e}"))?;
                let after_bytes = parts[1]
                    .parse::<u64>()
                    .map_err(|e| format!("invalid after_bytes: {e}"))?;
                let live_keys = parts[2]
                    .parse::<usize>()
                    .map_err(|e| format!("invalid live_keys: {e}"))?;
                return Ok(Response::Compacted {
                    before_bytes,
                    after_bytes,
                    live_keys,
                });
            }
            if let Some(rest) = line.strip_prefix("STATS ") {
                let mut live_keys = None;
                let mut log_bytes = None;
                for token in rest.split_whitespace() {
                    if let Some(v) = token.strip_prefix("keys=") {
                        live_keys = Some(
                            v.parse::<usize>()
                                .map_err(|e| format!("invalid keys count: {e}"))?,
                        );
                    } else if let Some(v) = token.strip_prefix("bytes=") {
                        log_bytes = Some(
                            v.parse::<u64>()
                                .map_err(|e| format!("invalid bytes count: {e}"))?,
                        );
                    }
                }
                if let (Some(live_keys), Some(log_bytes)) = (live_keys, log_bytes) {
                    return Ok(Response::Stats {
                        live_keys,
                        log_bytes,
                    });
                }
                return Err(format!("malformed STATS response: '{line}'"));
            }
            Err(format!("unrecognized server response: '{line}'"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_requests_including_spaces_in_values_and_crlf() {
        assert_eq!(parse_request("ping\r\n"), Ok(Request::Ping));
        assert_eq!(
            parse_request("SET greeting Hello from Rust!\r\n"),
            Ok(Request::Set {
                key: "greeting".to_string(),
                value: "Hello from Rust!".to_string(),
            })
        );
        assert_eq!(
            parse_request("GET greeting\n"),
            Ok(Request::Get {
                key: "greeting".to_string()
            })
        );
        assert_eq!(
            parse_request("DEL greeting"),
            Ok(Request::Del {
                key: "greeting".to_string()
            })
        );
        assert_eq!(parse_request("COMPACT"), Ok(Request::Compact));
        assert_eq!(parse_request("STATS"), Ok(Request::Stats));
        assert_eq!(parse_request("QUIT"), Ok(Request::Quit));
    }

    #[test]
    fn rejects_malformed_requests() {
        assert!(parse_request("").is_err());
        assert!(parse_request("   \r\n").is_err());
        assert!(parse_request("SET onlykey").is_err());
        assert!(parse_request("GET").is_err());
        assert!(parse_request("GET two keys").is_err());
        assert!(parse_request("PING extra").is_err());
        assert!(parse_request("DROP TABLE").is_err());
    }

    #[test]
    fn responses_round_trip_cleanly() {
        let samples = [
            Response::Pong,
            Response::Ok,
            Response::Value("hello world".to_string()),
            Response::Value(String::new()),
            Response::Deleted,
            Response::NotFound,
            Response::Compacted {
                before_bytes: 512,
                after_bytes: 96,
                live_keys: 3,
            },
            Response::Stats {
                live_keys: 3,
                log_bytes: 96,
            },
            Response::Bye,
            Response::Err("bad command".to_string()),
        ];

        for sample in samples {
            let wire = format_response(&sample);
            let parsed = parse_response(&wire).expect("response must parse back");
            assert_eq!(parsed, sample);
        }
    }
}
