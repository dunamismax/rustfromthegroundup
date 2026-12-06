use x01_2_three_line_banner::banner;

#[test]
fn banner_has_exact_three_lines() {
    let got = banner();
    assert!(
        !got.ends_with('\n'),
        "do not put a trailing \\n at the very end of the banner (got {got:?})"
    );
    let lines: Vec<&str> = got.split('\n').collect();
    assert_eq!(
        lines.len(),
        3,
        "expected 3 lines separated by \\n, got {} line(s): {lines:?}",
        lines.len()
    );
    assert_eq!(lines[0], "Rust", "first line should be \"Rust\"");
    assert_eq!(
        lines[1], "From The Ground",
        "second line should be \"From The Ground\""
    );
    assert_eq!(lines[2], "Up", "third line should be \"Up\"");
}
