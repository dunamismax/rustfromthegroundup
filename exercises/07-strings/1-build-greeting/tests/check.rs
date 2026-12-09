use x07_1_build_greeting::build_greeting;

#[test]
fn builds_excited_and_calm_greetings() {
    assert_eq!(
        build_greeting("Ada", true),
        "Hello, Ada!",
        "when excited is true, the greeting should end with '!'"
    );
    assert_eq!(
        build_greeting("Ada", false),
        "Hello, Ada.",
        "when excited is false, the greeting should end with '.'"
    );
}

#[test]
fn preserves_unicode_names() {
    assert_eq!(
        build_greeting("Renée", true),
        "Hello, Renée!",
        "UTF-8 characters in names should pass through unchanged"
    );
    assert_eq!(
        build_greeting("Rustacean", false),
        "Hello, Rustacean.",
        "expected 'Hello, Rustacean.' for calm greeting"
    );
}
