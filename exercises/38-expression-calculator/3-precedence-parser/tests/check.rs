use x38_3_precedence_parser::eval_add_mul;

#[test]
fn respects_multiplication_precedence_over_addition() {
    assert_eq!(eval_add_mul("42"), Ok(42));
    assert_eq!(
        eval_add_mul("2 + 3 * 4"),
        Ok(14),
        "* must bind tighter than +"
    );
    assert_eq!(eval_add_mul("2 * 3 + 4"), Ok(10));
    assert_eq!(eval_add_mul("1 + 2 * 3 + 4 * 5"), Ok(27));
}

#[test]
fn rejects_empty_and_malformed_expressions_without_panicking() {
    assert!(eval_add_mul("").is_err(), "empty input should return Err");
    assert!(
        eval_add_mul("   ").is_err(),
        "blank input should return Err"
    );
    assert!(
        eval_add_mul("2 +").is_err(),
        "trailing '+' should return Err"
    );
    assert!(
        eval_add_mul("2 * * 3").is_err(),
        "double '*' should return Err"
    );
    assert!(
        eval_add_mul("2 + x").is_err(),
        "invalid token should return Err"
    );
}
