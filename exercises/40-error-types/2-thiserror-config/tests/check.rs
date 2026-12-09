use std::error::Error;
use x40_2_thiserror_config::{SettingError, parse_positive_setting};

#[test]
fn parses_positive_setting() {
    assert_eq!(parse_positive_setting("workers", Some(" 8 ")), Ok(8));
}

#[test]
fn reports_missing_setting() {
    let err = parse_positive_setting("workers", None).expect_err("None must fail");
    assert_eq!(err, SettingError::Missing(String::from("workers")));
    assert_eq!(err.to_string(), "missing setting 'workers'");
}

#[test]
fn reports_invalid_int_with_source() {
    let err = parse_positive_setting("workers", Some("eight")).expect_err("non-int must fail");
    assert!(matches!(err, SettingError::InvalidInt { .. }));
    assert!(
        err.source().is_some(),
        "InvalidInt must expose ParseIntError as source"
    );
    assert_eq!(err.to_string(), "setting 'workers' is not a valid integer");
}

#[test]
fn rejects_zero_value() {
    let err = parse_positive_setting("workers", Some("0")).expect_err("zero must fail");
    assert_eq!(err, SettingError::MustBePositive(String::from("workers")));
    assert_eq!(
        err.to_string(),
        "setting 'workers' must be greater than zero"
    );
}
