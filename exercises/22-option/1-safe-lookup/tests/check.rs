use x22_1_safe_lookup::{find_first_even, safe_divide};

#[test]
fn finds_first_even_or_returns_none() {
    assert_eq!(
        find_first_even(&[1, 3, 8, 4]),
        Some(8),
        "expected first even number (8), not a later one"
    );
    assert_eq!(
        find_first_even(&[1, 3, 5]),
        None,
        "expected None when slice contains only odd numbers"
    );
    assert_eq!(
        find_first_even(&[]),
        None,
        "expected None for an empty slice"
    );
}

#[test]
fn divides_safely_without_panicking_on_zero() {
    assert_eq!(safe_divide(15, 3), Some(5), "expected 15 / 3 to be Some(5)");
    assert_eq!(
        safe_divide(15, 0),
        None,
        "expected division by zero to return None instead of panicking"
    );
}
