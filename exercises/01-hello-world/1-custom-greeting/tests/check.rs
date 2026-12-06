use x01_1_custom_greeting::greeting;

#[test]
fn returns_hello_rust() {
    let got = greeting();
    assert_eq!(
        got, "Hello, Rust!",
        "expected exactly \"Hello, Rust!\", got {got:?}: check the spelling, comma, capital letters, and exclamation mark"
    );
}
