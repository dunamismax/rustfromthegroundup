use x23_2_propagate_with_question_mark::{divide_pair, parse_pair};

#[test]
fn parses_valid_and_invalid_comma_pairs() {
    assert_eq!(parse_pair("20, 4"), Ok((20, 4)));
    assert_eq!(parse_pair(" -12 , 3 "), Ok((-12, 3)));
    assert!(parse_pair("20").is_err(), "missing comma should return Err");
    assert!(
        parse_pair("20, x").is_err(),
        "invalid second integer should return Err"
    );
}

#[test]
fn divides_pair_and_rejects_zero_divisor() {
    assert_eq!(divide_pair("20, 4"), Ok(5));
    assert_eq!(divide_pair("-12, 3"), Ok(-4));
    assert!(
        divide_pair("20, 0").is_err(),
        "division by zero should return Err rather than panicking"
    );
    assert!(
        divide_pair("bad").is_err(),
        "parse error from parse_pair should propagate via `?`"
    );
}
