use x32_2_fnmut_accumulator::{count_matching, repeat_indexed};

#[test]
fn repeat_indexed_passes_indices_in_order() {
    let mut collected = Vec::new();
    repeat_indexed(4, |i| collected.push(i * 10));
    assert_eq!(
        collected,
        vec![0, 10, 20, 30],
        "expected indices 0, 1, 2, 3 passed to action"
    );

    let mut called = 0;
    repeat_indexed(0, |_| called += 1);
    assert_eq!(called, 0, "repeat_indexed(0, ...) should not call action");
}

#[test]
fn count_matching_accepts_mutating_predicate() {
    let mut checks = 0;
    let matches = count_matching(&[3, 10, 7, 12, 1], |n| {
        checks += 1;
        n >= 7
    });
    assert_eq!(checks, 5, "predicate should be called once per element");
    assert_eq!(matches, 3, "expected 10, 7, and 12 to match");
}
