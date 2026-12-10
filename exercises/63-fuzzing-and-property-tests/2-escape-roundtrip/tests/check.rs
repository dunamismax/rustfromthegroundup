use proptest::prelude::*;
use x63_2_escape_roundtrip::{quote_csv_field, unquote_csv_field};

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn csv_field_round_trips_for_arbitrary_strings(field in ".*") {
        let encoded = quote_csv_field(&field);
        prop_assert!(encoded.starts_with('"') && encoded.ends_with('"'));
        prop_assert_eq!(unquote_csv_field(&encoded), Some(field));
    }

    #[test]
    fn unquote_never_panics_on_arbitrary_input(raw in ".*") {
        let _ = unquote_csv_field(&raw);
    }
}

#[test]
fn rejects_malformed_quoted_fields() {
    assert_eq!(unquote_csv_field(""), None);
    assert_eq!(unquote_csv_field("\""), None);
    assert_eq!(unquote_csv_field("plain"), None);
    assert_eq!(unquote_csv_field("\"bad\"quote\""), None);
    assert_eq!(
        unquote_csv_field("\"say \"\"hi\"\"\""),
        Some(String::from("say \"hi\""))
    );
}
