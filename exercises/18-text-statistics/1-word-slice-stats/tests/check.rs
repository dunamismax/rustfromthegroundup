use x18_1_word_slice_stats::{count_lines, longest_word};

#[test]
fn counts_lines_including_empty_and_crlf() {
    assert_eq!(count_lines(""), 0, "empty text has 0 lines");
    assert_eq!(
        count_lines("one line"),
        1,
        "single line without newline is 1"
    );
    assert_eq!(
        count_lines("first\r\nsecond\r\nthird\r\n"),
        3,
        "three CRLF-terminated lines should count as 3"
    );
}

#[test]
fn finds_longest_word_slice_after_trimming_punctuation() {
    assert_eq!(
        longest_word("Hello, ownership!"),
        "ownership",
        "trailing '!' should be stripped before comparing lengths"
    );
    assert_eq!(
        longest_word("first, exact!"),
        "first",
        "on a 5-char tie ('first' vs 'exact'), keep the first word"
    );
    assert_eq!(
        longest_word("!!! --- ???"),
        "",
        "punctuation-only input has no alphanumeric words"
    );
}
