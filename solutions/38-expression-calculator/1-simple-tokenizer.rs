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
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }
        let op = match ch {
            '+' => Some(Tok::Plus),
            '-' => Some(Tok::Minus),
            '*' => Some(Tok::Star),
            '/' => Some(Tok::Slash),
            _ => None,
        };
        if let Some(tok) = op {
            chars.next();
            tokens.push(tok);
            continue;
        }
        if ch.is_ascii_digit() {
            let mut raw = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    raw.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            let num = raw
                .parse::<i64>()
                .map_err(|e| format!("invalid integer '{raw}': {e}"))?;
            tokens.push(Tok::Num(num));
            continue;
        }
        return Err(format!("unexpected character '{ch}'"));
    }

    Ok(tokens)
}
