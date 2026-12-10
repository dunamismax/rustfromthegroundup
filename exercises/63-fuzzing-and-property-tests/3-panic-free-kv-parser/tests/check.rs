use proptest::prelude::*;
use x63_3_panic_free_kv_parser::parse_kv_line;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn never_panics_and_output_invariants_hold(line in ".*") {
        if let Some((key, value)) = parse_kv_line(&line) {
            prop_assert!(!key.is_empty());
            prop_assert!(!key.chars().any(char::is_whitespace));
            prop_assert_eq!(value, value.trim());
        }
    }

    #[test]
    fn round_trips_valid_key_and_value(
        key in "[a-zA-Z0-9_.-]{1,16}",
        value in "[a-zA-Z0-9=:/_-]{0,24}",
    ) {
        let line = format!("  {key} = {value}  ");
        prop_assert_eq!(parse_kv_line(&line), Some((key.as_str(), value.as_str())));
    }
}

#[test]
fn rejects_missing_equals_and_invalid_keys() {
    assert_eq!(parse_kv_line("no_equals_here"), None);
    assert_eq!(parse_kv_line("   = value"), None);
    assert_eq!(parse_kv_line("two words = value"), None);
    assert_eq!(parse_kv_line("url = a=b=c"), Some(("url", "a=b=c")));
}
