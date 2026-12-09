use x47_2_scoped_in_place_clamp::clamp_all_parallel;

#[test]
fn empty_slice_does_not_panic() {
    let mut values: [i64; 0] = [];
    clamp_all_parallel(&mut values, 0, 10, 4);
    assert_eq!(values, []);
}

#[test]
fn clamps_below_inside_and_above_bounds() {
    let mut values = [-10, 0, 5, 10, 25, -1, 11, 7];
    clamp_all_parallel(&mut values, 0, 10, 3);
    assert_eq!(
        values,
        [0, 0, 5, 10, 10, 0, 10, 7],
        "values outside 0..=10 should be clamped to the boundary"
    );
}

#[test]
fn zero_threads_still_clamps_every_element() {
    let mut values = [-5, 3, 99];
    clamp_all_parallel(&mut values, -2, 10, 0);
    assert_eq!(
        values,
        [-2, 3, 10],
        "threads = 0 should clamp to 1 worker and still clamp every value"
    );
}
