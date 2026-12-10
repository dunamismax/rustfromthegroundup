use x57_2_count_items_macro::count_exprs;

#[test]
fn counts_zero_one_and_many_expressions() {
    assert_eq!(count_exprs!(), 0, "expected 0 for empty invocation");
    assert_eq!(count_exprs!(42), 1, "expected 1 for single item");
    assert_eq!(
        count_exprs!("a", "b", "c",),
        3,
        "expected 3 with trailing comma"
    );
}

#[test]
fn does_not_evaluate_arguments() {
    // If the macro evaluated its arguments, `panic!()` would crash the test.
    let count = count_exprs!(panic!("must not run"), 1 + 2, "ok");
    assert_eq!(count, 3);
}
