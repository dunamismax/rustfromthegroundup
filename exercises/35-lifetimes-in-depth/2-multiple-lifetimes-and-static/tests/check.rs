use x35_2_multiple_lifetimes_and_static::{default_status, first_only, non_empty_or};

#[test]
fn first_only_allows_second_argument_to_drop_early() {
    let outer = String::from("keep me");
    let chosen: &str;
    {
        let inner = String::from("temporary");
        chosen = first_only(&outer, &inner);
    }
    assert_eq!(
        chosen, "keep me",
        "returned slice should stay valid after _secondary drops"
    );
}

#[test]
fn default_status_returns_static_literal() {
    let status: &'static str = default_status();
    assert_eq!(status, "ready");
}

#[test]
fn non_empty_or_returns_trimmed_candidate_or_fallback() {
    assert_eq!(non_empty_or("  active  ", "idle"), "active");
    assert_eq!(non_empty_or("   ", "idle"), "idle");
    assert_eq!(non_empty_or("", "idle"), "idle");
}
