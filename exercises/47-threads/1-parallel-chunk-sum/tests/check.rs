use x47_1_parallel_chunk_sum::parallel_sum;

#[test]
fn empty_slice_returns_zero() {
    assert_eq!(
        parallel_sum(&[], 4),
        0,
        "expected empty slice to return 0 without panicking"
    );
}

#[test]
fn zero_threads_clamps_to_one() {
    assert_eq!(
        parallel_sum(&[10, 20, 30], 0),
        60,
        "passing threads = 0 should clamp to 1 worker instead of dividing by zero"
    );
}

#[test]
fn more_threads_than_elements_works() {
    assert_eq!(
        parallel_sum(&[7, -2, 5], 12),
        10,
        "requesting more threads than elements should clamp cleanly"
    );
}

#[test]
fn large_range_matches_formula() {
    let values: Vec<i64> = (1..=1_000).collect();
    assert_eq!(
        parallel_sum(&values, 4),
        500_500,
        "sum of 1..=1000 across 4 scoped threads should equal 500_500"
    );
}
