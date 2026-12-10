use x59_2_clean_option_pipeline::parse_positive_port;

#[test]
fn parses_valid_positive_ports() {
    assert_eq!(parse_positive_port(Some("8080")), Some(8080));
    assert_eq!(parse_positive_port(Some("  443 \n")), Some(443));
    assert_eq!(parse_positive_port(Some("65535")), Some(65535));
}

#[test]
fn rejects_zero_missing_and_invalid_ports() {
    assert_eq!(
        parse_positive_port(Some("0")),
        None,
        "port 0 must be rejected as non-positive"
    );
    assert_eq!(parse_positive_port(Some("70000")), None);
    assert_eq!(parse_positive_port(Some("abc")), None);
    assert_eq!(parse_positive_port(Some("   ")), None);
    assert_eq!(parse_positive_port(None), None);
}
