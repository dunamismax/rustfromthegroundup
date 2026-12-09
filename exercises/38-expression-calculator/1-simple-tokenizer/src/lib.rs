//! # Exercise 1: Build an Integer Tokenizer
//!
//! Implement `lex_ints(input: &str) -> Result<Vec<Tok>, String>`:
//! - Skip ASCII/Unicode whitespace.
//! - Turn `+`, `-`, `*`, `/` into `Tok::Plus`, `Tok::Minus`, `Tok::Star`,
//!   `Tok::Slash`.
//! - Group consecutive ASCII digits (`'0'..='9'`) and parse them into
//!   `Tok::Num(i64)` (returning `Err(...)` if parsing overflows).
//! - Return `Err(format!("unexpected character '{ch}'"))` for any other
//!   character.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    Num(i64),
    Plus,
    Minus,
    Star,
    Slash,
}

pub fn lex_ints(input: &str) -> Result<Vec<Tok>, String> {
    let _ = input;
    todo!()
}
