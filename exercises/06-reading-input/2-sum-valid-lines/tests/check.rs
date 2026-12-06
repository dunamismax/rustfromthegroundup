use x06_2_sum_valid_lines::sum_valid_lines;

#[test]
fn sums_valid_lines_and_ignores_garbage_and_empty_lines() {
    let mut input = "10\n\nnot a number\r\n 25 \r\n-5\n".as_bytes();
    assert_eq!(
        sum_valid_lines(&mut input),
        30,
        "expected 10 + 25 - 5 = 30 (did you clear() the line buffer each loop and trim() CRLF?)"
    );
}

#[test]
fn returns_zero_on_immediate_eof() {
    let mut empty = "".as_bytes();
    assert_eq!(
        sum_valid_lines(&mut empty),
        0,
        "empty input (EOF) should return 0 without hanging"
    );
}
