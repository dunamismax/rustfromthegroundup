use x38_2_boxed_expr_eval::{Ast, Evaluate};

#[test]
fn evaluates_nested_arithmetic_and_negation() {
    // -((2 + 3) * 4) / 5 = -4
    let tree = Ast::Div(
        Box::new(Ast::Neg(Box::new(Ast::Mul(
            Box::new(Ast::Add(Box::new(Ast::Val(2)), Box::new(Ast::Val(3)))),
            Box::new(Ast::Val(4)),
        )))),
        Box::new(Ast::Val(5)),
    );
    assert_eq!(tree.evaluate(), Ok(-4));
}

#[test]
fn returns_error_on_division_by_zero_without_panicking() {
    let bad = Ast::Div(
        Box::new(Ast::Val(10)),
        Box::new(Ast::Add(
            Box::new(Ast::Val(3)),
            Box::new(Ast::Neg(Box::new(Ast::Val(3)))),
        )),
    );
    assert_eq!(bad.evaluate(), Err(String::from("division by zero")));
}
