use x17_1_scope_and_early_drop::{consume_and_measure, release_then_build};

#[test]
fn consumes_owned_string_and_returns_length() {
    let owned = String::from("cleanup");
    assert_eq!(
        consume_and_measure(owned),
        7,
        "expected byte length 7 for 'cleanup'"
    );
}

#[test]
fn releases_temporary_string_early_and_formats_summary() {
    assert_eq!(
        release_then_build("draft", "final"),
        "final (replaced 5 bytes)",
        "expected summary showing final label and the 5-byte length of 'draft'"
    );
    assert_eq!(
        release_then_build("", "empty"),
        "empty (replaced 0 bytes)",
        "empty temporary string has 0 bytes"
    );
}
