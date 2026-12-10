use x60_2_fix_off_by_one::first_at_least;

#[test]
fn finds_first_matching_index_including_edges_and_duplicates() {
    assert_eq!(first_at_least(&[], 5), None, "empty slice must return None");
    assert_eq!(first_at_least(&[10], 10), Some(0));
    assert_eq!(first_at_least(&[10], 11), None);
    assert_eq!(
        first_at_least(&[2, 4, 4, 4, 9], 4),
        Some(1),
        "must return the *first* duplicate equal to target"
    );
    assert_eq!(
        first_at_least(&[1, 3, 5, 7], 7),
        Some(3),
        "must not miss the last element (off-by-one check)"
    );
    assert_eq!(first_at_least(&[1, 3, 5, 7], 6), Some(3));
    assert_eq!(first_at_least(&[1, 3, 5, 7], 8), None);
}
