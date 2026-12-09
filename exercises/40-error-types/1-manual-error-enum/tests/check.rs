use std::error::Error;
use x40_1_manual_error_enum::{PortError, parse_port};

#[test]
fn parses_valid_port() {
    assert_eq!(parse_port(Some(" 8080 ")), Ok(8080));
}

#[test]
fn rejects_missing_and_empty_inputs() {
    let missing = parse_port(None).expect_err("None must return PortError::Missing");
    assert_eq!(missing, PortError::Missing);
    assert!(missing.source().is_none());
    assert!(!missing.to_string().is_empty());

    let blank = parse_port(Some("   ")).expect_err("blank input must return PortError::Missing");
    assert_eq!(blank, PortError::Missing);
}

#[test]
fn wraps_parse_int_error_and_exposes_source() {
    let err = parse_port(Some("abc")).expect_err("non-numeric port must fail");
    assert!(matches!(err, PortError::Parse(_)));
    assert!(
        err.source().is_some(),
        "PortError::Parse must return Some(inner) from Error::source()"
    );
    assert!(!err.to_string().is_empty());
}

#[test]
fn rejects_port_zero() {
    let err = parse_port(Some("0")).expect_err("port 0 must return PortError::Zero");
    assert_eq!(err, PortError::Zero);
    assert!(err.source().is_none());
    assert!(!err.to_string().is_empty());
}
