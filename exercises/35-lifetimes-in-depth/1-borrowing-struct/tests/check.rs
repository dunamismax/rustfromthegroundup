use x35_1_borrowing_struct::LineView;

#[test]
fn line_view_borrows_and_slices_outlive_temporary_struct() {
    let source = String::from("   hello rust world  ");
    let trimmed_out: &str;
    let first_out: &str;
    {
        let view = LineView::new(3, &source);
        assert_eq!(view.number, 3);
        trimmed_out = view.trimmed();
        first_out = view.first_word();
    }
    assert_eq!(
        trimmed_out, "hello rust world",
        "trimmed() should return &'a str without leading/trailing spaces"
    );
    assert_eq!(
        first_out, "hello",
        "first_word() should return the first whitespace-separated word"
    );
}

#[test]
fn handles_blank_text() {
    let blank = LineView::new(1, "   \t  ");
    assert_eq!(blank.trimmed(), "");
    assert_eq!(blank.first_word(), "");
}
