//! # Lesson 38: Expression Calculator
//!
//! Part 4: Abstraction (Project). First published 2026-12-09.
//!
//! A complete arithmetic expression calculator that tokenizes input into
//! tokens, parses precedence, parentheses, and unary minus into a boxed
//! abstract syntax tree via recursive descent, evaluates through a trait, and
//! reports clear errors without ever panicking on bad input or EOF.
//!
//! Run it with: `cargo run -p l38-expression-calculator`

// --- LESSON START ---

// Our crate is split into three focused modules:
// - `lexer`:  turns raw text like `"2 + 3 * 4"` into `Vec<Token>`.
// - `parser`: turns `&[Token]` into a recursive `Expr` tree using `Box<Expr>`.
// - `eval`:   defines the `Eval` trait and evaluates `Expr` to `Result<f64, CalcError>`.
pub mod eval;
pub mod lexer;
pub mod parser;

use std::fmt;
use std::io::{BufRead, Write};

pub use eval::{Eval, format_number};
pub use lexer::{Token, tokenize};
pub use parser::{BinOp, Expr, parse};

// Every failure mode across lexing, parsing, and evaluation is modeled as one
// structured enum with a clear, user-facing `Display` message (Lesson 37).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    EmptyInput,
    UnexpectedChar { ch: char, pos: usize },
    InvalidNumber { raw: String, pos: usize },
    UnexpectedEnd,
    UnexpectedToken { found: String },
    UnclosedParen,
    TrailingToken { found: String },
    DivisionByZero,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "empty expression"),
            Self::UnexpectedChar { ch, pos } => {
                write!(f, "unexpected character '{ch}' at position {pos}")
            }
            Self::InvalidNumber { raw, pos } => {
                write!(f, "invalid number '{raw}' at position {pos}")
            }
            Self::UnexpectedEnd => write!(f, "unexpected end of expression"),
            Self::UnexpectedToken { found } => write!(f, "unexpected token '{found}'"),
            Self::UnclosedParen => write!(f, "expected ')' to close '('"),
            Self::TrailingToken { found } => write!(f, "unexpected trailing token '{found}'"),
            Self::DivisionByZero => write!(f, "division by zero"),
        }
    }
}

// End-to-end pipeline: tokenize -> parse -> evaluate, propagating `CalcError`
// cleanly with `?` (Lesson 23).
pub fn evaluate(input: &str) -> Result<f64, CalcError> {
    let tokens = tokenize(input)?;
    let expr = parse(&tokens)?;
    expr.eval()
}

// Interactive calculator loop taking generic `impl BufRead` and `impl Write`
// so tests can feed expressions, garbage, CRLF, and EOF without a live terminal.
pub fn run_session<R: BufRead, W: Write>(reader: &mut R, writer: &mut W) -> Result<(), String> {
    writeln!(
        writer,
        "Expression Calculator (enter an expression, or 'quit' to exit)"
    )
    .map_err(|e| format!("failed to write banner: {e}"))?;

    let mut line = String::new();
    loop {
        line.clear();
        let bytes = reader
            .read_line(&mut line)
            .map_err(|e| format!("failed to read input: {e}"))?;
        if bytes == 0 {
            // EOF: exit cleanly without panicking.
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.eq_ignore_ascii_case("quit") || trimmed.eq_ignore_ascii_case("exit") {
            break;
        }

        match evaluate(trimmed) {
            Ok(value) => writeln!(writer, "= {}", format_number(value))
                .map_err(|e| format!("failed to write output: {e}"))?,
            Err(err) => writeln!(writer, "Error: {err}")
                .map_err(|e| format!("failed to write error: {e}"))?,
        }
    }

    writeln!(writer, "Goodbye!").map_err(|e| format!("failed to write farewell: {e}"))?;
    Ok(())
}

// --- LESSON END ---

// Automated tests (`cargo test -p l38-expression-calculator`): `#[test]` marks
// each test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{CalcError, evaluate, format_number, run_session};

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn evaluates_precedence_associativity_and_parentheses() {
        assert_close(evaluate("2 + 3 * 4").expect("valid"), 14.0);
        assert_close(evaluate("2 * 3 + 4").expect("valid"), 10.0);
        assert_close(evaluate("(2 + 3) * 4").expect("valid"), 20.0);
        assert_close(evaluate("((1 + 2) * (3 + 4))").expect("valid"), 21.0);
        assert_close(evaluate("10 - 3 - 2").expect("valid"), 5.0);
        assert_close(evaluate("24 / 6 / 2").expect("valid"), 2.0);
        assert_close(evaluate("1.5 * (4 + 2)").expect("valid"), 9.0);
    }

    #[test]
    fn evaluates_unary_minus_in_all_positions() {
        assert_close(evaluate("-5").expect("valid"), -5.0);
        assert_close(evaluate("--5").expect("valid"), 5.0);
        assert_close(evaluate("-(3 + 2) * 2").expect("valid"), -10.0);
        assert_close(evaluate("2 * -3").expect("valid"), -6.0);
        assert_close(evaluate("-5 + 12 / 4").expect("valid"), -2.0);
        assert_eq!(format_number(evaluate("-0").expect("valid")), "0");
    }

    #[test]
    fn reports_every_calc_error_variant_and_display_message() {
        let empty = evaluate("   ").expect_err("empty input must fail");
        assert_eq!(empty, CalcError::EmptyInput);
        assert_eq!(empty.to_string(), "empty expression");

        let bad_char = evaluate("2 + @").expect_err("unknown char must fail");
        assert_eq!(bad_char, CalcError::UnexpectedChar { ch: '@', pos: 4 });
        assert_eq!(
            bad_char.to_string(),
            "unexpected character '@' at position 4"
        );

        let bad_num = evaluate("1.2.3").expect_err("malformed float must fail");
        assert_eq!(
            bad_num,
            CalcError::InvalidNumber {
                raw: String::from("1.2.3"),
                pos: 0,
            }
        );
        assert_eq!(bad_num.to_string(), "invalid number '1.2.3' at position 0");

        let lone_dot = evaluate(".").expect_err("lone dot must fail");
        assert_eq!(
            lone_dot,
            CalcError::InvalidNumber {
                raw: String::from("."),
                pos: 0,
            }
        );

        let unexp_end = evaluate("2 +").expect_err("missing rhs must fail");
        assert_eq!(unexp_end, CalcError::UnexpectedEnd);
        assert_eq!(unexp_end.to_string(), "unexpected end of expression");

        let unexp_tok = evaluate("2 + * 3").expect_err("binary op where primary expected");
        assert_eq!(
            unexp_tok,
            CalcError::UnexpectedToken {
                found: String::from("*"),
            }
        );
        assert_eq!(unexp_tok.to_string(), "unexpected token '*'");

        let unclosed = evaluate("(2 + 3").expect_err("missing closing paren");
        assert_eq!(unclosed, CalcError::UnclosedParen);
        assert_eq!(unclosed.to_string(), "expected ')' to close '('");

        let trailing = evaluate("2 3").expect_err("trailing token");
        assert_eq!(
            trailing,
            CalcError::TrailingToken {
                found: String::from("3"),
            }
        );
        assert_eq!(trailing.to_string(), "unexpected trailing token '3'");

        let div_zero = evaluate("5 / (3 - 3)").expect_err("division by zero");
        assert_eq!(div_zero, CalcError::DivisionByZero);
        assert_eq!(div_zero.to_string(), "division by zero");
    }

    #[test]
    fn interactive_session_handles_valid_garbage_crlf_and_eof() {
        let input = "2 + 3 * 4\r\n\r\n1 / 0\r\nbad?\r\n";
        let mut reader = Cursor::new(input.as_bytes());
        let mut output = Vec::new();
        run_session(&mut reader, &mut output).expect("session should succeed");

        let text = String::from_utf8(output).expect("valid utf-8");
        assert!(text.contains("= 14"));
        assert!(text.contains("Error: division by zero"));
        assert!(text.contains("Error: unexpected character 'b' at position 0"));
        assert!(text.contains("Goodbye!"));
    }
}
