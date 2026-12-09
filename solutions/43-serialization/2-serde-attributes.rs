//! # Exercise 2: Rename Fields and Tag Enums with `serde`
//!
//! Implement `parse_event(raw: &str) -> Result<AuditEvent, serde_json::Error>`
//! and `serialize_event(event: &AuditEvent) -> Result<String, serde_json::Error>`:
//! - `AuditEvent` uses `#[serde(tag = "kind", rename_all = "snake_case")]` so
//!   JSON looks like `{"kind":"login","user_id":7}` or
//!   `{"kind":"logout","user_id":7,"reason":"timeout"}`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuditEvent {
    Login { user_id: u64 },
    Logout { user_id: u64, reason: String },
}

pub fn parse_event(raw: &str) -> Result<AuditEvent, serde_json::Error> {
    serde_json::from_str(raw)
}

pub fn serialize_event(event: &AuditEvent) -> Result<String, serde_json::Error> {
    serde_json::to_string(event)
}
