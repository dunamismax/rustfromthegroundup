use x12_2_borrow_array_and_labels::{both_start_with, count_above_borrowed};

#[test]
fn counts_borrowed_array_values_at_or_above_threshold() {
    let scores = [60, 75, 80, 95, 100];
    assert_eq!(
        count_above_borrowed(&scores, 80),
        3,
        "80, 95, and 100 are all >= 80 (did you use >= instead of >?)"
    );
    assert_eq!(
        count_above_borrowed(&scores, 101),
        0,
        "no scores are >= 101"
    );
}

#[test]
fn checks_shared_prefix_across_owned_and_literal_borrows() {
    let a = String::from("rust-book");
    let b = String::from("rust-cli");
    assert!(
        both_start_with(&a, &b, "rust-"),
        "both 'rust-book' and 'rust-cli' start with 'rust-'"
    );
    assert!(
        !both_start_with(&a, "cargo-cli", "rust-"),
        "'cargo-cli' does not start with 'rust-'"
    );
}
