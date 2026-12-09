use x14_1_string_slices::{after_colon, first_word};

#[test]
fn finds_first_word_slice() {
    assert_eq!(
        first_word("rust slices rock"),
        "rust",
        "expected 'rust' before the first space"
    );
    assert_eq!(
        first_word("single"),
        "single",
        "text with no spaces should be returned whole"
    );
    assert_eq!(
        first_word(" leading"),
        "",
        "a leading space means the slice before index 0 is empty"
    );
    assert_eq!(first_word(""), "", "empty input should return empty slice");
}

#[test]
fn extracts_trimmed_value_after_first_colon() {
    assert_eq!(
        after_colon("host: 127.0.0.1:8080"),
        "127.0.0.1:8080",
        "should split on the FIRST colon and trim surrounding whitespace"
    );
    assert_eq!(
        after_colon("mode:   fast  "),
        "fast",
        "should trim spaces around the value after ':'"
    );
    assert_eq!(
        after_colon("no colon here"),
        "",
        "missing colon should return an empty slice"
    );
}
