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

pub fn parse_command(_raw: &str) -> Result<Command, String> {
    todo!("parse one line-based KV protocol command")
}
