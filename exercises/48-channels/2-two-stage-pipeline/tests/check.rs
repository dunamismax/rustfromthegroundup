use x48_2_two_stage_pipeline::transform_pipeline;

#[test]
fn empty_input_returns_empty() {
    assert_eq!(
        transform_pipeline(Vec::new()),
        Vec::new(),
        "empty pipeline should return empty Vec without hanging"
    );
}

#[test]
fn doubles_and_filters_values_in_order() {
    let input = vec![1, 5, 3, 8, 4, 10, -2, 6];
    assert_eq!(
        transform_pipeline(input),
        vec![10, 16, 20, 12],
        "expected doubled values >= 10 in their original order"
    );
}

#[test]
fn handles_more_items_than_channel_bound() {
    let input: Vec<i64> = (1..=20).collect();
    let expected: Vec<i64> = (5..=20).map(|n| n * 2).collect();
    assert_eq!(
        transform_pipeline(input),
        expected,
        "bounded sync_channel(4) should stream all 20 items without deadlocking"
    );
}
