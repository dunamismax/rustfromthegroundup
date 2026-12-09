use x26_2_guards_and_at_bindings::{classify_status, evaluate_reading};

#[test]
fn classifies_status_codes_with_at_bindings() {
    assert_eq!(classify_status(200), "ok (200)");
    assert_eq!(classify_status(299), "ok (299)");
    assert_eq!(classify_status(404), "client (404)");
    assert_eq!(classify_status(502), "server (502)");
    assert_eq!(classify_status(301), "other (301)");
}

#[test]
fn evaluates_readings_with_match_guards() {
    assert_eq!(evaluate_reading(Some(120), 100), "above limit");
    assert_eq!(evaluate_reading(Some(-5), 100), "negative");
    assert_eq!(evaluate_reading(Some(0), 100), "within range");
    assert_eq!(evaluate_reading(Some(100), 100), "within range");
    assert_eq!(evaluate_reading(None, 100), "no reading");
}
