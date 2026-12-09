use std::collections::HashMap;
use x25_3_defaults_and_sorted_keys::{insert_if_absent, sorted_keys};

#[test]
fn inserts_default_only_when_key_is_missing() {
    let mut scores = HashMap::new();
    assert_eq!(
        insert_if_absent(&mut scores, String::from("ada"), 100),
        100,
        "missing key should get default_score 100"
    );
    assert_eq!(
        insert_if_absent(&mut scores, String::from("ada"), 50),
        100,
        "existing key 'ada' must keep its original score 100"
    );
}

#[test]
fn returns_keys_in_deterministic_sorted_order() {
    let mut scores = HashMap::new();
    scores.insert(String::from("zoe"), 10);
    scores.insert(String::from("ada"), 30);
    scores.insert(String::from("kai"), 20);
    assert_eq!(
        sorted_keys(&scores),
        vec![
            String::from("ada"),
            String::from("kai"),
            String::from("zoe"),
        ],
        "expected keys sorted alphabetically"
    );
}
