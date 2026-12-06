use x06_1_parse_or_default::parse_or_default;

#[test]
fn parses_valid_numbers_with_whitespace_and_crlf() {
    assert_eq!(parse_or_default("42", 0), 42, "plain integer should parse");
    assert_eq!(
        parse_or_default("  -17 \r\n", 0),
        -17,
        "did you call .trim() so spaces and \\r\\n are stripped?"
    );
}

#[test]
fn falls_back_to_default_on_bad_or_empty_input() {
    assert_eq!(
        parse_or_default("", 99),
        99,
        "empty input should return the default value"
    );
    assert_eq!(
        parse_or_default("hello", -1),
        -1,
        "non-numeric text should return the default value"
    );
    assert_eq!(
        parse_or_default("3.14", 5),
        5,
        "a decimal number is not a valid i32 and should return the default"
    );
}
