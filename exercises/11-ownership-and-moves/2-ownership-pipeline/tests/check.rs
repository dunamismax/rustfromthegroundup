use x11_2_ownership_pipeline::make_banner;

#[test]
fn trims_and_wraps_owned_string_into_banner() {
    let input = String::from("  Part 2: Ownership \r\n");
    assert_eq!(
        make_banner(input),
        "=== Part 2: Ownership ===",
        "expected trimmed text wrapped with '=== ' and ' ==='"
    );
}

#[test]
fn handles_empty_or_whitespace_only_input() {
    assert_eq!(
        make_banner(String::from("   ")),
        "===  ===",
        "whitespace-only input trims to empty string between banner markers"
    );
}
