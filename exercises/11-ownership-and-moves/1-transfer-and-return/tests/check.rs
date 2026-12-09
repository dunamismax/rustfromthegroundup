use x11_1_transfer_and_return::{add_suffix, char_count_and_return};

#[test]
fn transfers_string_adds_suffix_and_returns_ownership() {
    let base = String::from("rust");
    let updated = add_suffix(base, "-lang");
    assert_eq!(
        updated, "rust-lang",
        "expected 'rust' + '-lang' to equal 'rust-lang'"
    );
}

#[test]
fn returns_both_string_and_character_count() {
    let word = String::from("café");
    let (returned, count) = char_count_and_return(word);
    assert_eq!(
        returned, "café",
        "original String should be returned intact"
    );
    assert_eq!(
        count, 4,
        "did you count Unicode characters with .chars().count() rather than bytes?"
    );
}
