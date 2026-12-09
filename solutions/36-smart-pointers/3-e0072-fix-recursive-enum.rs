//! # Exercise 3: Fix a Recursive Enum With `Box` (`E0072`)
//!
//! This starter fails to compile with error `E0072` because `ExprNode::Neg`
//! embeds another `ExprNode` directly by value, giving the enum infinite size.
//! Run `cargo check -p x36-3-e0072-fix-recursive-enum`, read the error, and
//! wrap the recursive `ExprNode` in `Box<ExprNode>` (and `Box::new(...)` in
//! `negate`) so the package compiles cleanly.

// Wrapping the recursive field in `Box<ExprNode>` gives `ExprNode` a known,
// finite size on the stack.
pub enum ExprNode {
    Num(i32),
    Neg(Box<ExprNode>),
}

impl ExprNode {
    pub fn negate(self) -> Self {
        Self::Neg(Box::new(self))
    }

    pub fn eval(&self) -> i32 {
        match self {
            Self::Num(n) => *n,
            Self::Neg(inner) => -inner.eval(),
        }
    }
}
