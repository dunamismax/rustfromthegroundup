use x20_2_consuming_draft::DraftNote;

#[test]
fn builds_and_publishes_note() {
    let mut note = DraftNote::new(String::from("Reminder"));
    assert_eq!(note.char_count(), 0, "new draft should have 0 body chars");

    note.append("buy");
    note.append("milk");
    assert_eq!(
        note.char_count(),
        8,
        "expected 'buy milk' to have 8 characters"
    );

    let published = note.publish();
    assert_eq!(
        published, "Reminder: buy milk",
        "expected publish() to format `{{title}}: {{body}}`"
    );
}

#[test]
fn counts_unicode_characters_not_bytes() {
    let mut note = DraftNote::new(String::from("Cafe"));
    note.append("café");
    assert_eq!(
        note.char_count(),
        4,
        "expected char_count() to count Unicode chars (4), not UTF-8 bytes (5)"
    );
    assert_eq!(note.publish(), "Cafe: café");
}
