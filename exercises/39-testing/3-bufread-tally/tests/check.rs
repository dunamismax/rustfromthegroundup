use x39_3_bufread_tally::tally_stream;

#[test]
fn tallies_numbers_with_blank_lines_and_crlf() {
    let input: &[u8] = b"10\r\n\r\n-4\n  25 \r\n\n";
    assert_eq!(
        tally_stream(input),
        Ok((3, 31)),
        "expected 3 numbers summing to 31 across LF and CRLF lines"
    );
}

#[test]
fn empty_stream_returns_zero_count_and_sum() {
    let input: &[u8] = b"";
    assert_eq!(tally_stream(input), Ok((0, 0)));
}

#[test]
fn reports_one_based_line_number_on_bad_input() {
    let input: &[u8] = b"10\n\nnot-a-number\n20\n";
    let err = tally_stream(input).expect_err("garbage line must return Err");
    assert!(
        err.contains("line 3"),
        "error should name 1-based line 3 (blank lines still advance the line number), got: {err}"
    );
}
