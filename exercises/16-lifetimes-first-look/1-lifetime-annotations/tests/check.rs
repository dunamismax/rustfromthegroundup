use x16_1_lifetime_annotations::{longer, pick_non_empty};

#[test]
fn picks_longer_slice_or_first_on_tie() {
    assert_eq!(
        longer("cat", "elephant"),
        "elephant",
        "expected 'elephant' (8 bytes) over 'cat' (3 bytes)"
    );
    assert_eq!(
        longer("left", "side"),
        "left",
        "on equal byte length (4 vs 4), should return the first slice"
    );
}

#[test]
fn picks_trimmed_primary_or_fallback() {
    assert_eq!(
        pick_non_empty("  hello  ", "default"),
        "hello",
        "non-empty trimmed primary should be returned"
    );
    assert_eq!(
        pick_non_empty("   \t\n ", "default"),
        "default",
        "whitespace-only primary should fall back to 'default'"
    );
}
