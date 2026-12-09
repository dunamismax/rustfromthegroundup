use x33_1_countdown_iterator::{Countdown, drain_countdown};

#[test]
fn countdown_yields_values_down_to_one_then_none() {
    let mut c = Countdown::new(3);
    assert_eq!(c.next(), Some(3), "first item should be start (3)");
    assert_eq!(c.next(), Some(2), "second item should be 2");
    assert_eq!(c.next(), Some(1), "third item should be 1");
    assert_eq!(c.next(), None, "should return None after 1");
    assert_eq!(c.next(), None, "subsequent calls should stay None");
}

#[test]
fn drain_countdown_handles_zero_and_positive_starts() {
    assert_eq!(drain_countdown(4), vec![4, 3, 2, 1]);
    assert_eq!(
        drain_countdown(0),
        Vec::<u32>::new(),
        "Countdown::new(0) should yield no items"
    );
}
