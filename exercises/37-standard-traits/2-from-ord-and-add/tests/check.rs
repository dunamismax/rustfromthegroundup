use x37_2_from_ord_and_add::{DurationSec, sorted_durations, total_duration};

#[test]
fn from_into_and_add_work_on_duration_sec() {
    let a = DurationSec::from(45);
    let b: DurationSec = 15.into();
    assert_eq!(a + b, DurationSec(60));
}

#[test]
fn total_and_sorted_durations_use_add_default_and_ord() {
    let list = vec![
        DurationSec::from(90),
        DurationSec::from(15),
        DurationSec::from(45),
    ];
    assert_eq!(total_duration(&list), DurationSec(150));
    assert_eq!(total_duration(&[]), DurationSec(0));
    assert_eq!(
        sorted_durations(list),
        vec![DurationSec(15), DurationSec(45), DurationSec(90)]
    );
}
