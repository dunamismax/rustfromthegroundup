use std::collections::HashMap;
use x28_3_sorted_prefix_search::search_by_prefix;

#[test]
fn finds_matching_entries_case_insensitively_in_sorted_order() {
    let mut contacts = HashMap::new();
    contacts.insert(String::from("Alice"), String::from("555-0002"));
    contacts.insert(String::from("Ada"), String::from("555-0001"));
    contacts.insert(String::from("Bob"), String::from("555-0003"));

    assert_eq!(
        search_by_prefix(&contacts, "a"),
        vec![
            (String::from("Ada"), String::from("555-0001")),
            (String::from("Alice"), String::from("555-0002")),
        ],
        "expected Ada then Alice in ascending order"
    );
    assert_eq!(
        search_by_prefix(&contacts, "AL"),
        vec![(String::from("Alice"), String::from("555-0002"))],
        "prefix search should be ASCII case-insensitive"
    );
    assert!(
        search_by_prefix(&contacts, "z").is_empty(),
        "non-matching prefix should return an empty vector"
    );
}
