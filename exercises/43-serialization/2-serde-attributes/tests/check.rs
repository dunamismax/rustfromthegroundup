use x43_2_serde_attributes::{AuditEvent, parse_event, serialize_event};

#[test]
fn parses_and_serializes_internally_tagged_events() {
    let login = parse_event(r#"{"kind":"login","user_id":7}"#).expect("valid login");
    assert_eq!(login, AuditEvent::Login { user_id: 7 });

    let logout = AuditEvent::Logout {
        user_id: 7,
        reason: String::from("timeout"),
    };
    let json = serialize_event(&logout).expect("serialize logout");
    assert!(json.contains("\"kind\":\"logout\""));
    assert!(json.contains("\"reason\":\"timeout\""));
    assert_eq!(parse_event(&json).expect("round-trip"), logout);
}

#[test]
fn rejects_unknown_event_kind() {
    assert!(
        parse_event(r#"{"kind":"unknown","user_id":1}"#).is_err(),
        "unknown tag variant must fail deserialization"
    );
}
