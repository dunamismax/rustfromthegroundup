use x07_2_utf8_metrics::{count_vowels, extra_utf8_bytes};

#[test]
fn computes_extra_utf8_bytes_for_ascii_and_unicode() {
    assert_eq!(
        extra_utf8_bytes("Rust"),
        0,
        "pure ASCII uses 1 byte per character, so there are 0 extra bytes"
    );
    assert_eq!(
        extra_utf8_bytes("café"),
        1,
        "'é' uses 2 UTF-8 bytes for 1 character, so 'café' has 1 extra byte"
    );
    assert_eq!(
        extra_utf8_bytes("🎵"),
        3,
        "'🎵' uses 4 UTF-8 bytes for 1 character, so it has 3 extra bytes"
    );
    assert_eq!(
        extra_utf8_bytes(""),
        0,
        "an empty string has 0 bytes and 0 characters"
    );
}

#[test]
fn counts_ascii_vowels_across_utf8_text() {
    assert_eq!(
        count_vowels("Hello, Rust!"),
        3,
        "'Hello, Rust!' has 3 ASCII vowels: e, o, u"
    );
    assert_eq!(
        count_vowels("AEIOUaeiou"),
        10,
        "both uppercase and lowercase vowels should be counted"
    );
    assert_eq!(
        count_vowels("🎵 rhythm"),
        0,
        "emoji and consonants should not be counted as ASCII vowels"
    );
}
