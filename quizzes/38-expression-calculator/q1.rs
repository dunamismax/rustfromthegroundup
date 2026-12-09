enum Expr {
    Num(i32),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn eval(&self) -> i32 {
        match self {
            Self::Num(n) => *n,
            Self::Neg(e) => -e.eval(),
            Self::Add(l, r) => l.eval() + r.eval(),
            Self::Mul(l, r) => l.eval() * r.eval(),
        }
    }
}

fn main() {
    let expr = Expr::Mul(
        Box::new(Expr::Neg(Box::new(Expr::Add(
            Box::new(Expr::Num(2)),
            Box::new(Expr::Num(3)),
        )))),
        Box::new(Expr::Num(4)),
    );
    println!("{}", expr.eval());
}
