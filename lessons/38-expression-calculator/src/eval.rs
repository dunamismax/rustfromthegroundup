//! Evaluator (`src/eval.rs`): defines the `Eval` trait and evaluates `Expr`.

use crate::{BinOp, CalcError, Expr};

// Defining evaluation as a trait (`Eval`, Lesson 30) decouples what can be
// evaluated from the concrete AST representation.
pub trait Eval {
    fn eval(&self) -> Result<f64, CalcError>;
}

impl Eval for Expr {
    fn eval(&self) -> Result<f64, CalcError> {
        match self {
            Self::Number(value) => Ok(*value),
            Self::Neg(inner) => Ok(-inner.eval()?),
            Self::Binary { op, left, right } => {
                let lhs = left.eval()?;
                let rhs = right.eval()?;
                match op {
                    BinOp::Add => Ok(lhs + rhs),
                    BinOp::Sub => Ok(lhs - rhs),
                    BinOp::Mul => Ok(lhs * rhs),
                    BinOp::Div => {
                        if rhs == 0.0 {
                            Err(CalcError::DivisionByZero)
                        } else {
                            Ok(lhs / rhs)
                        }
                    }
                }
            }
        }
    }
}

// Normalizes `-0.0` to `0` so `-0` never prints an awkward minus sign.
pub fn format_number(value: f64) -> String {
    let cleaned = if value == 0.0 { 0.0 } else { value };
    format!("{cleaned}")
}

#[cfg(test)]
mod tests {
    use super::{Eval, format_number};
    use crate::{BinOp, CalcError, Expr};

    #[test]
    fn evaluates_ast_and_catches_division_by_zero() {
        let expr = Expr::Binary {
            op: BinOp::Div,
            left: Box::new(Expr::Number(9.0)),
            right: Box::new(Expr::Number(2.0)),
        };
        assert_eq!(expr.eval(), Ok(4.5));

        let bad = Expr::Binary {
            op: BinOp::Div,
            left: Box::new(Expr::Number(9.0)),
            right: Box::new(Expr::Number(0.0)),
        };
        assert_eq!(bad.eval(), Err(CalcError::DivisionByZero));
        assert_eq!(format_number(-0.0), "0");
    }
}
