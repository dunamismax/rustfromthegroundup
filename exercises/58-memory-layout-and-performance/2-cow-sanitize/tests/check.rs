use std::borrow::Cow;

use x58_2_cow_sanitize::sanitize_identifier;

#[test]
fn borrows_clean_identifiers_without_allocating() {
    let clean = sanitize_identifier("user_id_42");
    assert!(
        matches!(clean, Cow::Borrowed("user_id_42")),
        "expected Cow::Borrowed for an already-clean identifier"
    );

    let empty = sanitize_identifier("");
    assert!(
        matches!(empty, Cow::Borrowed("")),
        "empty string needs no allocation"
    );
}

#[test]
fn allocates_only_when_characters_need_replacement() {
    let dirty = sanitize_identifier("hello-world! 2026");
    assert!(
        matches!(dirty, Cow::Owned(_)),
        "expected Cow::Owned when characters are rewritten"
    );
    assert_eq!(dirty.as_ref(), "hello_world__2026");
}
