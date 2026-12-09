use x45_1_section_header::parse_section_header;

#[test]
fn parses_valid_headers_with_optional_comments() {
    assert_eq!(parse_section_header("[server]"), Ok(String::from("server")));
    assert_eq!(
        parse_section_header("  [ db.primary-1 ]  # main db "),
        Ok(String::from("db.primary-1"))
    );
    assert_eq!(
        parse_section_header("[cache] ; inline"),
        Ok(String::from("cache"))
    );
}

#[test]
fn rejects_malformed_headers() {
    assert!(parse_section_header("server]").is_err(), "missing '['");
    assert!(parse_section_header("[server").is_err(), "missing ']'");
    assert!(parse_section_header("[   ]").is_err(), "empty name");
    assert!(
        parse_section_header("[bad name]").is_err(),
        "spaces in name"
    );
    assert!(
        parse_section_header("[server] extra").is_err(),
        "non-comment trailing text"
    );
}
