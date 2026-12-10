use x61_3_reuse_buffer::count_matching_tokens;

#[test]
fn counts_case_insensitive_matches_accurately() {
    let lines = [
        "INFO started service",
        "WARN disk nearly full",
        "ERROR timeout while retrying warn",
    ];
    let targets = ["warn", "ERROR"];
    assert_eq!(
        count_matching_tokens(&lines, &targets),
        3,
        "expected WARN, ERROR, and warn (3 matches)"
    );
    assert_eq!(count_matching_tokens(&[], &targets), 0);
    assert_eq!(count_matching_tokens(&lines, &[]), 0);
}
