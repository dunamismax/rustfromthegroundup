use x48_3_channel_worker_pool::cube_in_pool;

#[test]
fn empty_inputs_returns_empty() {
    assert_eq!(
        cube_in_pool(&[], 4),
        Vec::new(),
        "empty slice should return an empty vector"
    );
}

#[test]
fn zero_workers_clamps_to_one() {
    assert_eq!(
        cube_in_pool(&[2, -3], 0),
        vec![(0, 8), (1, -27)],
        "workers = 0 should clamp to 1 worker"
    );
}

#[test]
fn cubes_many_items_sorted_by_index() {
    let inputs: Vec<i64> = (-5..=5).collect();
    let expected: Vec<(usize, i64)> = inputs
        .iter()
        .enumerate()
        .map(|(i, &v)| (i, v * v * v))
        .collect();
    assert_eq!(
        cube_in_pool(&inputs, 3),
        expected,
        "expected (index, value^3) pairs sorted by index"
    );
}
