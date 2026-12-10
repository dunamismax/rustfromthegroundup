use x58_3_preallocated_vec::build_squares;

#[test]
fn produces_exact_squares_with_zero_reallocations() {
    let (small, reallocs) = build_squares(5);
    assert_eq!(small, vec![0, 1, 4, 9, 16]);
    assert_eq!(
        reallocs, 0,
        "expected 0 capacity transitions when preallocated"
    );

    let (large, large_reallocs) = build_squares(500);
    assert_eq!(large.len(), 500);
    assert_eq!(large[499], 499 * 499);
    assert_eq!(
        large_reallocs, 0,
        "preallocated Vec should never reallocate while pushing 500 items"
    );

    let (empty, empty_reallocs) = build_squares(0);
    assert!(empty.is_empty());
    assert_eq!(empty_reallocs, 0);
}
