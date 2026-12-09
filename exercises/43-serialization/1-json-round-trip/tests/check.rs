use x43_1_json_round_trip::{Book, from_json, to_json};

#[test]
fn round_trips_full_book_and_omits_none_notes() {
    let book = Book {
        title: String::from("Rust Systems"),
        author: String::from("Ada"),
        pages: 320,
        tags: vec![String::from("rust"), String::from("systems")],
        notes: None,
    };

    let json = to_json(&book).expect("serialization succeeds");
    assert!(
        !json.contains("\"notes\""),
        "None notes must be omitted from JSON"
    );
    let parsed = from_json(&json).expect("deserialization succeeds");
    assert_eq!(parsed, book);
}

#[test]
fn applies_defaults_for_missing_optional_fields() {
    let minimal = r#"{"title":"Tiny","author":"Grace","pages":42}"#;
    let parsed = from_json(minimal).expect("defaults should fill missing tags and notes");
    assert!(parsed.tags.is_empty());
    assert_eq!(parsed.notes, None);
}
