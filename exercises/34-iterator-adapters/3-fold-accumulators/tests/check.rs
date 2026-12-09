use x34_3_fold_accumulators::{digits_to_number, longest_word_len};

#[test]
fn digits_to_number_folds_base_ten_digits() {
    assert_eq!(digits_to_number(&[4, 2, 7]), 427);
    assert_eq!(digits_to_number(&[1, 0, 0, 5]), 1005);
    assert_eq!(
        digits_to_number(&[]),
        0,
        "empty slice should return the initial fold value 0"
    );
}

#[test]
fn longest_word_len_handles_sentences_and_blank_text() {
    assert_eq!(longest_word_len("rust iterator adapters"), 8);
    assert_eq!(longest_word_len("   "), 0);
    assert_eq!(longest_word_len(""), 0);
}
