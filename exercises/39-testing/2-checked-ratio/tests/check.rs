use x39_2_checked_ratio::ratio_percent;

#[test]
fn computes_exact_and_floored_percentages() {
    assert_eq!(ratio_percent(0, 10), 0);
    assert_eq!(ratio_percent(3, 4), 75);
    assert_eq!(ratio_percent(2, 3), 66);
    assert_eq!(ratio_percent(5, 5), 100);
}

#[test]
fn handles_large_u32_without_overflow() {
    assert_eq!(
        ratio_percent(50_000_000, 100_000_000),
        50,
        "compute in u64 before multiplying by 100 so u32 does not overflow"
    );
}

#[test]
#[should_panic(expected = "total must be positive")]
fn panics_when_total_is_zero() {
    let _ = ratio_percent(0, 0);
}

#[test]
#[should_panic(expected = "part exceeds total")]
fn panics_when_part_exceeds_total() {
    let _ = ratio_percent(7, 5);
}
