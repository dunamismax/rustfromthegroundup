use x48_1_fan_in_word_counts::count_words_parallel;

#[test]
fn empty_documents_returns_empty_vec() {
    assert_eq!(
        count_words_parallel(Vec::new()),
        Vec::new(),
        "empty input should return an empty vector immediately"
    );
}

#[test]
fn counts_words_and_preserves_index_order() {
    let docs = vec![
        String::from("one two three"),
        String::from("   "),
        String::from("fearless\tconcurrency\nin Rust"),
        String::from("single"),
    ];
    assert_eq!(
        count_words_parallel(docs),
        vec![(0, 3), (1, 0), (2, 4), (3, 1)],
        "expected (index, word_count) sorted by document index"
    );
}
