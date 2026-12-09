use x39_1_parse_line_item::parse_item;

#[test]
fn parses_valid_items_with_whitespace() {
    assert_eq!(
        parse_item("  Apples : 4 "),
        Ok((String::from("Apples"), 4)),
        "expected trimmed name and quantity 4"
    );
    assert_eq!(
        parse_item("USB-C cable:12"),
        Ok((String::from("USB-C cable"), 12)),
        "expected hyphenated name and quantity 12"
    );
}

#[test]
fn rejects_missing_colon() {
    let err = parse_item("Apples 4").expect_err("input without ':' must fail");
    assert!(
        err.contains("':'"),
        "error should mention missing ':' separator, got: {err}"
    );
}

#[test]
fn rejects_empty_name() {
    let err = parse_item("   : 3").expect_err("blank item name must fail");
    assert!(
        err.to_lowercase().contains("empty"),
        "error should explain empty name, got: {err}"
    );
}

#[test]
fn rejects_zero_or_non_numeric_quantity() {
    let err_zero = parse_item("Apples: 0").expect_err("zero quantity must fail");
    assert!(
        err_zero.contains("at least 1"),
        "zero quantity error should say 'at least 1', got: {err_zero}"
    );
    assert!(
        parse_item("Apples: -2").is_err(),
        "negative quantity must fail"
    );
    assert!(
        parse_item("Apples: two").is_err(),
        "non-numeric quantity must fail"
    );
}
