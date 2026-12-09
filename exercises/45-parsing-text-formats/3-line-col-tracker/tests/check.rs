use x45_3_line_col_tracker::line_and_col;

#[test]
fn computes_one_based_line_and_col_across_lf_crlf_and_unicode() {
    let text = "caf\u{00e9}\r\nhi";
    // 'c'(0) 'a'(1) 'f'(2) 'é'(3..5) '\r'(5) '\n'(6) 'h'(7) 'i'(8)
    assert_eq!(line_and_col(text, 0), Some((1, 1)));
    assert_eq!(line_and_col(text, 3), Some((1, 4)));
    assert_eq!(line_and_col(text, 7), Some((2, 1)));
    assert_eq!(line_and_col(text, 8), Some((2, 2)));
    assert_eq!(line_and_col(text, text.len()), Some((2, 3)));
}

#[test]
fn rejects_out_of_bounds_and_mid_utf8_offsets() {
    let text = "caf\u{00e9}";
    assert_eq!(
        line_and_col(text, 4),
        None,
        "byte offset 4 falls inside the 2-byte UTF-8 character"
    );
    assert_eq!(line_and_col(text, 99), None);
}
