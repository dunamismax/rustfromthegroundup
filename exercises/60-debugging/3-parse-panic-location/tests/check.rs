use x60_3_parse_panic_location::parse_panic_location;

#[test]
fn parses_standard_panic_headers() {
    assert_eq!(
        parse_panic_location("thread 'main' panicked at src/main.rs:42:9:"),
        Some(("src/main.rs", 42, 9))
    );
    assert_eq!(
        parse_panic_location("thread 'worker-2' panicked at C:\\proj\\lib.rs:108:15:"),
        Some(("C:\\proj\\lib.rs", 108, 15)),
        "splitting from the right (`rsplit_once`) preserves Windows drive letters like `C:`"
    );
    assert_eq!(
        parse_panic_location("thread 'main' panicked at lessons/60/src/main.rs:7:1"),
        Some(("lessons/60/src/main.rs", 7, 1))
    );
}

#[test]
fn returns_none_on_malformed_lines() {
    assert_eq!(
        parse_panic_location("note: run with RUST_BACKTRACE=1"),
        None
    );
    assert_eq!(
        parse_panic_location("thread 'main' panicked at src/main.rs:abc:9:"),
        None
    );
    assert_eq!(
        parse_panic_location("thread 'main' panicked at :10:2:"),
        None
    );
}
