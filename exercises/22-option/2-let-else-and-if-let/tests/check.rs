use x22_2_let_else_and_if_let::{format_email_domain, greet_optional};

#[test]
fn formats_domain_for_valid_and_invalid_emails() {
    assert_eq!(
        format_email_domain("ada@example.com"),
        "domain: example.com",
        "expected 'domain: example.com' after '@'"
    );
    assert_eq!(
        format_email_domain("no-at-sign"),
        "invalid",
        "expected \"invalid\" when '@' is missing"
    );
    assert_eq!(
        format_email_domain("@example.com"),
        "invalid",
        "expected \"invalid\" when username before '@' is empty"
    );
    assert_eq!(
        format_email_domain("ada@"),
        "invalid",
        "expected \"invalid\" when domain after '@' is empty"
    );
}

#[test]
fn greets_named_user_or_guest() {
    assert_eq!(
        greet_optional(Some("Grace")),
        "Hello, Grace!",
        "expected personalized greeting for Some(\"Grace\")"
    );
    assert_eq!(
        greet_optional(None),
        "Hello, guest!",
        "expected fallback greeting for None"
    );
}
