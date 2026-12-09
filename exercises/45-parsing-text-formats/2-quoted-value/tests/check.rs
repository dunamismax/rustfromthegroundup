use x45_2_quoted_value::parse_quoted;

#[test]
fn decodes_escapes_in_single_pass() {
    assert_eq!(
        parse_quoted(r#""Hello, \"Rust\"!\nC:\\bin\t#keep" ; comment"#),
        Ok(String::from("Hello, \"Rust\"!\nC:\\bin\t#keep"))
    );
    // Single-pass scan must decode `\\"` as literal backslash followed by closing quote.
    assert_eq!(parse_quoted(r#""end\\""#), Ok(String::from("end\\")));
}

#[test]
fn rejects_unclosed_unknown_escape_and_trailing_garbage() {
    assert!(parse_quoted("plain").is_err(), "missing opening quote");
    assert!(parse_quoted(r#""unclosed"#).is_err(), "unclosed quote");
    assert!(parse_quoted(r#""bad\x""#).is_err(), "unknown escape \\x");
    assert!(
        parse_quoted(r#""ok" junk"#).is_err(),
        "unexpected trailing junk"
    );
}
