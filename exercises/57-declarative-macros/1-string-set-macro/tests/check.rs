use x57_1_string_set_macro::string_set;

#[test]
fn creates_empty_and_populated_sets_without_caller_imports() {
    let empty = string_set![];
    assert!(empty.is_empty(), "empty string_set![] should have len 0");

    let langs = string_set!["rust", "c", "rust",];
    assert_eq!(
        langs.len(),
        2,
        "duplicates should collapse into 2 unique elements"
    );
    assert!(langs.contains("rust"));
    assert!(langs.contains("c"));
}
