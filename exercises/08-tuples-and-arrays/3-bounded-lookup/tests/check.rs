use x08_3_bounded_lookup::bounded_lookup;

#[test]
fn returns_elements_for_valid_indices() {
    let table = [100, 200, 300, 400, 500];
    assert_eq!(
        bounded_lookup(table, 0, -1),
        100,
        "index 0 should return the first element (100)"
    );
    assert_eq!(
        bounded_lookup(table, 4, -1),
        500,
        "index 4 is the last valid index of a 5-element array"
    );
}

#[test]
fn returns_fallback_for_out_of_bounds_indices() {
    let table = [100, 200, 300, 400, 500];
    assert_eq!(
        bounded_lookup(table, 5, -1),
        -1,
        "index 5 is equal to table.len() and must return fallback without panicking"
    );
    assert_eq!(
        bounded_lookup(table, 999, 0),
        0,
        "large out-of-bounds index should return fallback"
    );
}
