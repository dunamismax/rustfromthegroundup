use x12_1_borrow_to_inspect::{count_words, longer_byte_len};

#[test]
fn counts_words_across_literals_and_borrowed_strings() {
    let owned = String::from("  borrow   without\tmoving\n");
    assert_eq!(
        count_words(&owned),
        3,
        "expected 3 words after collapsing repeated whitespace"
    );
    assert_eq!(
        count_words("rust"),
        1,
        "single word with no spaces should count as 1"
    );
    assert_eq!(
        count_words("   \r\n "),
        0,
        "whitespace-only string should have 0 words"
    );
    // `owned` must remain usable after borrowing it above.
    assert_eq!(owned.trim(), "borrow   without\tmoving");
}

#[test]
fn compares_byte_lengths_without_moving_inputs() {
    let first = String::from("short");
    let second = String::from("much longer");
    assert_eq!(
        longer_byte_len(&first, &second),
        11,
        "expected 11 (length of 'much longer')"
    );
    assert_eq!(
        longer_byte_len("café", "abc"),
        5,
        "'café' is 5 UTF-8 bytes vs 3 bytes for 'abc'"
    );
}
