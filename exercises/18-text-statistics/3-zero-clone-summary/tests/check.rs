use x18_3_zero_clone_summary::{count_matching_words, longer_trimmed};

#[test]
fn counts_matching_words_case_insensitively_after_trimming_punctuation() {
    let sample = "Rust, rust! RUST? rusty (rust).";
    assert_eq!(
        count_matching_words(sample, "rust"),
        4,
        "expected 4 exact case-insensitive matches for 'rust' (not 'rusty')"
    );
    assert_eq!(
        count_matching_words("no matches here", "rust"),
        0,
        "expected 0 when target word does not appear"
    );
}

#[test]
fn returns_longer_trimmed_slice_without_allocating() {
    assert_eq!(
        longer_trimmed("   hi   ", "  rust  "),
        "rust",
        "'rust' (4 bytes) is longer than 'hi' (2 bytes) after trimming"
    );
    assert_eq!(
        longer_trimmed("  left ", "  side "),
        "left",
        "on a tie after trimming (4 vs 4), should return the trimmed first slice"
    );
}
