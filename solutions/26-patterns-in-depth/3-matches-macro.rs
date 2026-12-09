//! # Exercise 3: Checking Patterns With `matches!`
//!
//! Using the `Token` enum below, implement two functions with `matches!`:
//! - `is_punctuation(token: &Token) -> bool`: return `true` for `Token::Comma`
//!   or `Token::Semicolon`, and `false` otherwise.
//! - `is_positive_number(token: &Token) -> bool`: return `true` only when
//!   `token` is `Token::Number(n)` with `*n > 0`.

#[derive(Debug)]
pub enum Token {
    Number(i32),
    Word(String),
    Comma,
    Semicolon,
}

pub fn is_punctuation(token: &Token) -> bool {
    matches!(token, Token::Comma | Token::Semicolon)
}

pub fn is_positive_number(token: &Token) -> bool {
    matches!(token, Token::Number(n) if *n > 0)
}
