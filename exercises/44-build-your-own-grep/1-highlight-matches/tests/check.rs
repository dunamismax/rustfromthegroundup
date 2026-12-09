use x44_1_highlight_matches::{RED, RESET, highlight_ascii};

#[test]
fn highlights_case_sensitive_and_case_insensitive_matches() {
    assert_eq!(highlight_ascii("hello world", "rust", false, true), None);
    assert_eq!(highlight_ascii("hello", "", false, true), None);
    assert_eq!(
        highlight_ascii("Rust and rust", "rust", false, false),
        Some(String::from("Rust and rust"))
    );
    assert_eq!(
        highlight_ascii("Rust and rust", "rust", true, true),
        Some(format!("{RED}Rust{RESET} and {RED}rust{RESET}")),
        "must preserve original case ('Rust' and 'rust') when highlighting"
    );
    assert_eq!(
        highlight_ascii("aaaa", "aa", false, true),
        Some(format!("{RED}aa{RESET}{RED}aa{RESET}")),
        "matches must be non-overlapping"
    );
}
