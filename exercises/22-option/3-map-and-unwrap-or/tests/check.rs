use x22_3_map_and_unwrap_or::{doubled_or_fallback, label_bytes_or_zero};

#[test]
fn computes_label_bytes_or_zero() {
    assert_eq!(
        label_bytes_or_zero(Some("rust")),
        4,
        "expected byte length 4 for Some(\"rust\")"
    );
    assert_eq!(
        label_bytes_or_zero(Some("")),
        0,
        "expected 0 for Some(\"\")"
    );
    assert_eq!(label_bytes_or_zero(None), 0, "expected 0 fallback for None");
}

#[test]
fn doubles_present_value_or_uses_fallback() {
    assert_eq!(
        doubled_or_fallback(Some(7), 99),
        14,
        "expected Some(7) to become 14"
    );
    assert_eq!(
        doubled_or_fallback(None, 99),
        99,
        "expected None to return the fallback value 99"
    );
}
