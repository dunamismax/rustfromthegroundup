//! # Exercise 1: JSON Round-Trip with `serde`
//!
//! Implement `to_json(book: &Book) -> Result<String, serde_json::Error>` and
//! `from_json(raw: &str) -> Result<Book, serde_json::Error>` for `Book`:
//! - `to_json` formats `book` using `serde_json::to_string_pretty`.
//! - `from_json` parses JSON text back into a `Book`, applying `#[serde(default)]`
//!   so missing `tags` default to an empty `Vec` and missing `notes` default to `None`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub pages: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

pub fn to_json(book: &Book) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(book)
}

pub fn from_json(raw: &str) -> Result<Book, serde_json::Error> {
    serde_json::from_str(raw)
}
