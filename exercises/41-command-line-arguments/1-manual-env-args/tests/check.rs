use x41_1_manual_env_args::{ScanConfig, parse_flag_args};

#[test]
fn parses_minimal_and_full_flags() {
    assert_eq!(
        parse_flag_args(&["scan", "notes.txt"]),
        Ok(ScanConfig {
            target: String::from("notes.txt"),
            verbose: false,
            limit: None,
        })
    );

    assert_eq!(
        parse_flag_args(&["scan", "-v", "--limit", "25", "logs/"]),
        Ok(ScanConfig {
            target: String::from("logs/"),
            verbose: true,
            limit: Some(25),
        })
    );
}

#[test]
fn rejects_missing_or_duplicate_target() {
    assert!(
        parse_flag_args(&["scan", "--verbose"]).is_err(),
        "missing positional target must fail"
    );
    assert!(
        parse_flag_args(&["scan", "a.txt", "b.txt"]).is_err(),
        "extra positional target must fail"
    );
}

#[test]
fn rejects_bad_limit_and_unknown_flags() {
    assert!(
        parse_flag_args(&["scan", "--limit"]).is_err(),
        "--limit with no following value must fail"
    );
    assert!(
        parse_flag_args(&["scan", "--limit", "0", "a.txt"]).is_err(),
        "--limit 0 must be rejected"
    );
    assert!(
        parse_flag_args(&["scan", "--limit", "abc", "a.txt"]).is_err(),
        "non-numeric --limit must fail"
    );
    assert!(
        parse_flag_args(&["scan", "--unknown", "a.txt"]).is_err(),
        "unknown flag must fail"
    );
}
