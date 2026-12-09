use x23_3_recoverable_vs_fallback::{parse_percentage, percentage_or_default};

#[test]
fn validates_percentages_between_0_and_100() {
    assert_eq!(parse_percentage("0"), Ok(0));
    assert_eq!(parse_percentage("75"), Ok(75));
    assert_eq!(parse_percentage(" 100 "), Ok(100));
    assert!(
        parse_percentage("101").is_err(),
        "101 exceeds 100 and should return Err"
    );
    assert!(
        parse_percentage("-5").is_err(),
        "negative values should return Err"
    );
    assert!(
        parse_percentage("fifty").is_err(),
        "non-numeric text should return Err"
    );
}

#[test]
fn falls_back_without_panicking() {
    assert_eq!(percentage_or_default("80", 50), 80);
    assert_eq!(
        percentage_or_default("150", 50),
        50,
        "out-of-range percentage should fall back to default 50"
    );
    assert_eq!(
        percentage_or_default("oops", 25),
        25,
        "unparseable text should fall back to default 25"
    );
}
