enum Expr {
    Num(i32),
    Add(Expr, Expr),
}

fn main() {
    let _e = Expr::Add(Expr::Num(1), Expr::Num(2));
}
