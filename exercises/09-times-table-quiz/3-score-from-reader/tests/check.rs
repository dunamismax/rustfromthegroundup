use x09_3_score_from_reader::score_from_reader;

#[test]
fn scores_valid_answers_ignoring_garbage_and_crlf() {
    let questions = [(3, 4), (6, 7), (9, 8)];
    let mut input = "\r\nhello\r\n12\r\n40\r\nnope\n72\n".as_bytes();
    assert_eq!(
        score_from_reader(questions, &mut input),
        (2, 3),
        "expected 2 correct out of 3 answered after skipping blank and garbage lines"
    );
}

#[test]
fn stops_cleanly_on_early_and_immediate_eof() {
    let questions = [(3, 4), (6, 7), (9, 8)];
    let mut empty = "".as_bytes();
    assert_eq!(
        score_from_reader(questions, &mut empty),
        (0, 0),
        "immediate EOF should return (0, 0) without hanging"
    );

    let mut partial = "12\nbad\n".as_bytes();
    assert_eq!(
        score_from_reader(questions, &mut partial),
        (1, 1),
        "EOF after 1 valid answer and 1 garbage line should return (1, 1)"
    );
}
