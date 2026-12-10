use x61_2_dedup_fast_set::dedup_preserve_order;

#[test]
fn deduplicates_while_preserving_first_seen_order() {
    let input = ["rust", "cargo", "rust", "clippy", "cargo", "miri"];
    assert_eq!(
        dedup_preserve_order(&input),
        vec!["rust", "cargo", "clippy", "miri"]
    );
    assert_eq!(dedup_preserve_order(&[]), Vec::<&str>::new());
    assert_eq!(
        dedup_preserve_order(&["same", "same", "same"]),
        vec!["same"]
    );
}
