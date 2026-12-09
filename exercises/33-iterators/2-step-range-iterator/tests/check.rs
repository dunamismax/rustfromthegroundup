use x33_2_step_range_iterator::StepRange;

fn drain(range: StepRange) -> Vec<i32> {
    let mut out = Vec::new();
    for v in range {
        out.push(v);
    }
    out
}

#[test]
fn steps_across_positive_and_negative_ranges() {
    assert_eq!(drain(StepRange::new(0, 10, 2)), vec![0, 2, 4, 6, 8]);
    assert_eq!(drain(StepRange::new(-5, 6, 3)), vec![-5, -2, 1, 4]);
    assert_eq!(drain(StepRange::new(1, 2, 5)), vec![1]);
}

#[test]
fn handles_empty_and_non_positive_step_without_looping() {
    assert_eq!(
        drain(StepRange::new(5, 5, 1)),
        Vec::<i32>::new(),
        "empty range start == end should yield nothing"
    );
    assert_eq!(
        drain(StepRange::new(10, 5, 1)),
        Vec::<i32>::new(),
        "start > end should yield nothing"
    );
    assert_eq!(
        drain(StepRange::new(0, 5, 0)),
        Vec::<i32>::new(),
        "step == 0 must return None immediately"
    );
    assert_eq!(
        drain(StepRange::new(0, 5, -2)),
        Vec::<i32>::new(),
        "negative step must return None immediately"
    );
}
