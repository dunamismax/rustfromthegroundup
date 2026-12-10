//! # Exercise 3: Line-Based KV Protocol Parser
//!
//! Implement `parse_command(raw: &str) -> Result<Command, String>` supporting
//! case-insensitive commands terminated by optional `\r\n`:
//! - `"PING"` -> `Command::Ping`, `"STATS"` -> `Command::Stats`, `"QUIT"` ->
//!   `Command::Quit`.
//! - `"GET <key>"` -> `Command::Get(key)` and `"DEL <key>"` ->
//!   `Command::Del(key)` (rejecting missing or whitespace-containing keys).
//! - `"SET <key> <value>"` -> `Command::Set { key, value }` where `<value>`
//!   preserves internal spaces (rejecting missing values or whitespace inside
//!   `<key>`).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Ping,
    Stats,
    Quit,
    Get(String),
    Del(String),
    Set { key: String, value: String },
}

pub fn parse_command(raw: &str) -> Result<Command, String> {
    let line = raw.trim_end_matches(['\r', '\n']);
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
        return Err("empty command".to_string());
    }

    let (verb, rest) = match trimmed.split_once(' ') {
        Some((head, tail)) => (head, Some(tail)),
        None => (trimmed, None),
    };

    match verb.to_ascii_uppercase().as_str() {
        "PING" => reject_extra_args("PING", rest).map(|()| Command::Ping),
        "STATS" => reject_extra_args("STATS", rest).map(|()| Command::Stats),
        "QUIT" => reject_extra_args("QUIT", rest).map(|()| Command::Quit),
        "GET" => parse_key_only("GET", rest).map(Command::Get),
        "DEL" => parse_key_only("DEL", rest).map(Command::Del),
        "SET" => {
            let Some(args) = rest else {
                return Err("usage: SET <key> <value>".to_string());
            };
            let Some((key, value)) = args.split_once(' ') else {
                return Err("usage: SET <key> <value>".to_string());
            };
            if key.is_empty() || key.chars().any(char::is_whitespace) {
                return Err("key must be non-empty and contain no whitespace".to_string());
            }
            Ok(Command::Set {
                key: key.to_string(),
                value: value.to_string(),
            })
        }
        other => Err(format!("unknown command '{other}'")),
    }
}

fn reject_extra_args(verb: &str, rest: Option<&str>) -> Result<(), String> {
    if rest.is_some_and(|r| !r.trim().is_empty()) {
        return Err(format!("{verb} takes no arguments"));
    }
    Ok(())
}

fn parse_key_only(verb: &str, rest: Option<&str>) -> Result<String, String> {
    let Some(arg) = rest else {
        return Err(format!("usage: {verb} <key>"));
    };
    let key = arg.trim();
    if key.is_empty() || key.chars().any(char::is_whitespace) {
        return Err(format!("usage: {verb} <key>"));
    }
    Ok(key.to_string())
}
