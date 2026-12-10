use std::time::Duration;
use x61_1_median_duration::min_and_median;

#[test]
fn computes_min_and_median_from_unsorted_samples() {
    assert_eq!(min_and_median(&[]), None);
    assert_eq!(
        min_and_median(&[Duration::from_millis(7)]),
        Some((Duration::from_millis(7), Duration::from_millis(7)))
    );

    let samples = [
        Duration::from_micros(900),
        Duration::from_micros(120),
        Duration::from_micros(150),
        Duration::from_micros(140),
        Duration::from_micros(130),
    ];
    assert_eq!(
        min_and_median(&samples),
        Some((Duration::from_micros(120), Duration::from_micros(140))),
        "median should ignore the 900us outlier spike"
    );
}
