enum Expr {
    Num(i32),
    Add(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn eval(&self) -> Result<i32, &'static str> {
        match self {
            Self::Num(n) => Ok(*n),
            Self::Add(l, r) => Ok(l.eval()? + r.eval()?),
            Self::Div(l, r) => {
                let rhs = r.eval()?;
                if rhs == 0 {
                    Err("division by zero")
                } else {
                    Ok(l.eval()? / rhs)
                }
            }
        }
    }
}

fn main() {
    let expr = Expr::Add(
        Box::new(Expr::Num(1)),
        Box::new(Expr::Div(Box::new(Expr::Num(8)), Box::new(Expr::Num(0)))),
    );
    println!("{:?}", expr.eval());
}
