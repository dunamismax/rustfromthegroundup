use x28_1_contact_book_crud::PhoneBook;

#[test]
fn adds_finds_and_deletes_case_insensitively() {
    let mut book = PhoneBook::empty();
    assert!(book.add("Ada", "555-0101").is_ok());
    assert!(
        book.add("ada", "555-9999").is_err(),
        "duplicate name (ignoring case) should return Err"
    );
    assert!(
        book.add("   ", "555-0101").is_err(),
        "empty name should return Err"
    );
    assert!(
        book.add("Grace", "").is_err(),
        "empty phone should return Err"
    );

    assert_eq!(
        book.find("ADA"),
        Some("555-0101"),
        "find should match case-insensitively"
    );
    assert_eq!(book.find("Nobody"), None);

    assert_eq!(
        book.delete("ada"),
        Ok(String::from("555-0101")),
        "delete should return the removed phone number"
    );
    assert!(
        book.delete("ada").is_err(),
        "deleting an already-removed contact should return Err"
    );
}
