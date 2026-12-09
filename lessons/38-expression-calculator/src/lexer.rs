//! Lexer (`src/lexer.rs`): turns raw text into a flat stream of `Token`s.

use std::fmt;

use crate::CalcError;

// A TOKEN is one meaningful atomic piece of an expression -- a number, an
// operator, or a parenthesis -- after whitespace has been stripped away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{n}"),
            Self::Plus => write!(f, "+"),
            Self::Minus => write!(f, "-"),
            Self::Star => write!(f, "*"),
            Self::Slash => write!(f, "/"),
            Self::LParen => write!(f, "("),
            Self::RParen => write!(f, ")"),
        }
    }
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    // `.char_indices().peekable()` lets us inspect the next character without
    // consuming it and record exact byte positions for error messages.
    let mut chars = input.char_indices().peekable();

    while let Some(&(pos, ch)) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        let single = match ch {
            '+' => Some(Token::Plus),
            '-' => Some(Token::Minus),
            '*' => Some(Token::Star),
            '/' => Some(Token::Slash),
            '(' => Some(Token::LParen),
            ')' => Some(Token::RParen),
            _ => None,
        };
        if let Some(tok) = single {
            chars.next();
            tokens.push(tok);
            continue;
        }

        if ch.is_ascii_digit() || ch == '.' {
            let mut raw = String::new();
            while let Some(&(_, next_ch)) = chars.peek() {
                if next_ch.is_ascii_digit() || next_ch == '.' {
                    raw.push(next_ch);
                    chars.next();
                } else {
                    break;
                }
            }
            let value = raw.parse::<f64>().map_err(|_| CalcError::InvalidNumber {
                raw: raw.clone(),
                pos,
            })?;
            tokens.push(Token::Number(value));
            continue;
        }

        return Err(CalcError::UnexpectedChar { ch, pos });
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{Token, tokenize};
    use crate::CalcError;

    #[test]
    fn tokenizes_numbers_operators_and_parentheses() {
        let toks = tokenize(" (12.5 + -3) * 4 / 2 ").expect("valid tokens");
        assert_eq!(
            toks,
            vec![
                Token::LParen,
                Token::Number(12.5),
                Token::Plus,
                Token::Minus,
                Token::Number(3.0),
                Token::RParen,
                Token::Star,
                Token::Number(4.0),
                Token::Slash,
                Token::Number(2.0),
            ]
        );
    }

    #[test]
    fn rejects_invalid_characters_and_malformed_numbers() {
        assert_eq!(
            tokenize("1 + $"),
            Err(CalcError::UnexpectedChar { ch: '$', pos: 4 })
        );
        assert_eq!(
            tokenize("3.1.4"),
            Err(CalcError::InvalidNumber {
                raw: String::from("3.1.4"),
                pos: 0,
            })
        );
    }
}
