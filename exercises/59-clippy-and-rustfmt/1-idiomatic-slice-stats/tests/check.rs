use x59_1_idiomatic_slice_stats::{has_any_negative, sum_positive_evens};

#[test]
fn sums_positive_evens_only() {
    let nums = vec![-4, -2, 0, 1, 2, 3, 4, 6];
    assert_eq!(
        sum_positive_evens(&nums),
        12,
        "expected 2 + 4 + 6 = 12; ignore negatives, zero, and odd numbers"
    );
    assert_eq!(sum_positive_evens(&[]), 0);
    assert_eq!(sum_positive_evens(&[-8, 1, 3, 5]), 0);
}

#[test]
fn detects_negative_values() {
    assert!(has_any_negative(&[1, 0, -1]));
    assert!(!has_any_negative(&[0, 1, 2, 3]));
    assert!(!has_any_negative(&[]));
}
