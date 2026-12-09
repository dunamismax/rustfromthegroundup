use x25_1_word_counter::{count_words, lookup_count};

#[test]
fn counts_words_and_looks_them_up_case_insensitively() {
    let counts = count_words("Red blue RED green red");
    assert_eq!(
        lookup_count(&counts, "red"),
        3,
        "expected 'red' (ignoring ASCII case) to appear 3 times"
    );
    assert_eq!(
        lookup_count(&counts, "BLUE"),
        1,
        "lookup_count should lowercase the query word"
    );
    assert_eq!(
        lookup_count(&counts, "yellow"),
        0,
        "missing words should return 0"
    );
}

#[test]
fn handles_empty_text() {
    let counts = count_words("   ");
    assert!(counts.is_empty(), "whitespace-only input has no words");
    assert_eq!(lookup_count(&counts, "anything"), 0);
}
