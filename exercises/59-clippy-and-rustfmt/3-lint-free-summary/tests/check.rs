use x59_3_lint_free_summary::format_score_summary;

#[test]
fn formats_empty_and_non_empty_summaries() {
    assert_eq!(
        format_score_summary("Ada", &[]),
        "Ada: no scores",
        "empty slice should return `<name>: no scores`"
    );
    assert_eq!(
        format_score_summary("Ada", &[80, 90, 100]),
        "Ada: 3 scores (sum=270, avg=90)"
    );
    assert_eq!(
        format_score_summary("Lin", &[10, 15]),
        "Lin: 2 scores (sum=25, avg=12)"
    );
}
