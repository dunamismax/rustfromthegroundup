use x16_2_independent_lifetimes::{keep_left, longer_slice};

#[test]
fn returned_left_slice_outlives_inner_other_string() {
    let outer = String::from("persists");
    let kept: &str;
    {
        let inner = String::from("short-lived");
        kept = keep_left(&outer, &inner);
    }
    assert_eq!(
        kept, "persists",
        "returned reference should outlive `inner` because its lifetime is tied only to `left`"
    );
}

#[test]
fn picks_longer_integer_slice() {
    let short = [1, 2];
    let long = [10, 20, 30, 40];
    let tie = [9, 8];
    assert_eq!(
        longer_slice(&short, &long),
        &[10, 20, 30, 40],
        "expected the 4-element slice over the 2-element slice"
    );
    assert_eq!(
        longer_slice(&short, &tie),
        &[1, 2],
        "on equal slice length, should return the first slice"
    );
}
