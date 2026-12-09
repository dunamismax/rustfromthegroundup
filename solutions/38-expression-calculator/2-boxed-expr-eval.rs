//! # Exercise 2: Evaluate a Boxed AST Through a Trait
//!
//! Implement `Evaluate` for the recursive `Ast` enum:
//! - `Ast::Val(n)` returns `Ok(*n)`.
//! - `Ast::Neg(inner)` returns `Ok(-inner.evaluate()?)`.
//! - `Ast::Add(l, r)` and `Ast::Mul(l, r)` evaluate both children and add or
//!   multiply them.
//! - `Ast::Div(l, r)` returns `Err(String::from("division by zero"))` when the
//!   right side evaluates to `0`, otherwise performs integer division `lhs / rhs`.

#[derive(Debug, PartialEq, Eq)]
pub enum Ast {
    Val(i64),
    Neg(Box<Ast>),
    Add(Box<Ast>, Box<Ast>),
    Mul(Box<Ast>, Box<Ast>),
    Div(Box<Ast>, Box<Ast>),
}

pub trait Evaluate {
    fn evaluate(&self) -> Result<i64, String>;
}

impl Evaluate for Ast {
    fn evaluate(&self) -> Result<i64, String> {
        match self {
            Self::Val(n) => Ok(*n),
            Self::Neg(inner) => Ok(-inner.evaluate()?),
            Self::Add(l, r) => Ok(l.evaluate()? + r.evaluate()?),
            Self::Mul(l, r) => Ok(l.evaluate()? * r.evaluate()?),
            Self::Div(l, r) => {
                let lhs = l.evaluate()?;
                let rhs = r.evaluate()?;
                if rhs == 0 {
                    Err(String::from("division by zero"))
                } else {
                    Ok(lhs / rhs)
                }
            }
        }
    }
}
