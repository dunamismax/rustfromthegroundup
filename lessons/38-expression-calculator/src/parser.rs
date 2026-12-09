//! Parser (`src/parser.rs`): builds a boxed abstract syntax tree (`Expr`)
//! using recursive descent to respect operator precedence and parentheses.

use std::fmt;

use crate::{CalcError, Token};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Add => write!(f, "+"),
            Self::Sub => write!(f, "-"),
            Self::Mul => write!(f, "*"),
            Self::Div => write!(f, "/"),
        }
    }
}

// An ABSTRACT SYNTAX TREE (AST) represents the nested structure of an
// expression. Because `Expr` contains child `Expr`s, we wrap them in
// `Box<Expr>` (Lesson 36) so the enum has a finite size on the stack.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    Neg(Box<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{n}"),
            Self::Neg(inner) => write!(f, "(-{inner})"),
            Self::Binary { op, left, right } => write!(f, "({left} {op} {right})"),
        }
    }
}

// A borrowing struct with a lifetime parameter `'a` (Lesson 35): `Parser<'a>`
// reads `&'a [Token]` in place without cloning the token vector.
struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

// RECURSIVE DESCENT encodes operator precedence directly into function call
// order (lowest precedence at the top, highest at the bottom):
//
//   expr    := term (('+' | '-') term)*
//   term    := unary (('*' | '/') unary)*
//   unary   := '-' unary | primary
//   primary := NUMBER | '(' expr ')'
impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<Token> {
        let tok = self.peek()?;
        self.pos += 1;
        Some(tok)
    }

    fn parse_expr(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_term()?;
        // Looping left-to-right makes `+` and `-` left-associative:
        // `10 - 3 - 2` parses as `((10 - 3) - 2)`.
        while let Some(op) = match self.peek() {
            Some(Token::Plus) => Some(BinOp::Add),
            Some(Token::Minus) => Some(BinOp::Sub),
            _ => None,
        } {
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_unary()?;
        while let Some(op) = match self.peek() {
            Some(Token::Star) => Some(BinOp::Mul),
            Some(Token::Slash) => Some(BinOp::Div),
            _ => None,
        } {
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, CalcError> {
        if matches!(self.peek(), Some(Token::Minus)) {
            self.advance();
            let operand = self.parse_unary()?;
            return Ok(Expr::Neg(Box::new(operand)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, CalcError> {
        match self.advance() {
            Some(Token::Number(n)) => Ok(Expr::Number(n)),
            Some(Token::LParen) => {
                let inner = self.parse_expr()?;
                match self.advance() {
                    Some(Token::RParen) => Ok(inner),
                    _ => Err(CalcError::UnclosedParen),
                }
            }
            Some(other) => Err(CalcError::UnexpectedToken {
                found: other.to_string(),
            }),
            None => Err(CalcError::UnexpectedEnd),
        }
    }
}

pub fn parse(tokens: &[Token]) -> Result<Expr, CalcError> {
    if tokens.is_empty() {
        return Err(CalcError::EmptyInput);
    }
    let mut parser = Parser::new(tokens);
    let expr = parser.parse_expr()?;
    if let Some(extra) = parser.peek() {
        return Err(CalcError::TrailingToken {
            found: extra.to_string(),
        });
    }
    Ok(expr)
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::{CalcError, tokenize};

    #[test]
    fn parser_builds_precedence_and_associativity_trees() {
        let expr = parse(&tokenize("2 + 3 * 4").expect("toks")).expect("ast");
        assert_eq!(expr.to_string(), "(2 + (3 * 4))");

        let grouped = parse(&tokenize("(2 + 3) * 4").expect("toks")).expect("ast");
        assert_eq!(grouped.to_string(), "((2 + 3) * 4)");

        let left_assoc = parse(&tokenize("10 - 3 - 2").expect("toks")).expect("ast");
        assert_eq!(left_assoc.to_string(), "((10 - 3) - 2)");

        let unary = parse(&tokenize("-(3 + 2)").expect("toks")).expect("ast");
        assert_eq!(unary.to_string(), "(-(3 + 2))");
    }

    #[test]
    fn parser_rejects_empty_unclosed_and_trailing_tokens() {
        assert_eq!(parse(&[]), Err(CalcError::EmptyInput));
        assert_eq!(
            parse(&tokenize("(1 + 2").expect("toks")),
            Err(CalcError::UnclosedParen)
        );
        assert_eq!(
            parse(&tokenize("1 + 2)").expect("toks")),
            Err(CalcError::TrailingToken {
                found: String::from(")"),
            })
        );
    }
}
