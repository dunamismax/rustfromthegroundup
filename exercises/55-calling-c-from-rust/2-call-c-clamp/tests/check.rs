use x55_2_call_c_clamp::clamp_all;

#[test]
fn clamps_elements_in_place_and_counts_changes() {
    let mut values = [-10, 0, 5, 10, 25];
    let changed = clamp_all(&mut values, 0, 10).expect("valid bounds");
    assert_eq!(changed, 2, "expected -10 and 25 to be clamped (2 changes)");
    assert_eq!(values, [0, 0, 5, 10, 10]);
}

#[test]
fn handles_empty_slice_and_rejects_inverted_range() {
    let mut empty: [i32; 0] = [];
    assert_eq!(clamp_all(&mut empty, -5, 5), Ok(0));

    let mut data = [1, 2, 3];
    assert!(
        clamp_all(&mut data, 10, 5).is_err(),
        "lo > hi must return Err without modifying the slice"
    );
    assert_eq!(data, [1, 2, 3]);
}
