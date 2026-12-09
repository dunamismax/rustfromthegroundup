use x08_2_array_stats::array_stats;

#[test]
fn summarizes_positive_values() {
    assert_eq!(
        array_stats([10, 4, 25, 11]),
        (4, 25, 50),
        "expected (min=4, max=25, sum=50) for [10, 4, 25, 11]"
    );
}

#[test]
fn handles_all_negative_values_without_zero_bug() {
    assert_eq!(
        array_stats([-10, -2, -30, -8]),
        (-30, -2, -50),
        "did you initialize min and max from values[0] rather than 0?"
    );
}

#[test]
fn handles_uniform_array() {
    assert_eq!(
        array_stats([7; 4]),
        (7, 7, 28),
        "expected (7, 7, 28) for [7; 4]"
    );
}
