use x19_1_book_record::{book_summary, create_book};

#[test]
fn creates_book_with_matching_fields() {
    let book = create_book(String::from("Rust Foundations"), String::from("Ada"), 240);
    assert_eq!(
        book.title, "Rust Foundations",
        "expected title field to store the passed title"
    );
    assert_eq!(
        book.author, "Ada",
        "expected author field to store the passed author"
    );
    assert_eq!(book.pages, 240, "expected pages field to store 240");
}

#[test]
fn formats_summary_without_consuming_book() {
    let book = create_book(String::from("Pointers"), String::from("Grace"), 95);
    assert_eq!(
        book_summary(&book),
        "Pointers by Grace (95 pages)",
        "expected exact format `{{title}} by {{author}} ({{pages}} pages)`"
    );
    assert_eq!(
        book.title, "Pointers",
        "book should remain usable after borrowing it in book_summary"
    );
}
