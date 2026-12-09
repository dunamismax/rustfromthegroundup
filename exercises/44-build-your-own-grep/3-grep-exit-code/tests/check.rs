use x44_3_grep_exit_code::{grep_exit_code, search_reader};

#[test]
fn searches_lines_preserving_one_based_numbers_and_crlf() {
    let input: &[u8] = b"alpha\r\nRust line\r\nother\nRUST again\n";
    let hits = search_reader(input, "rust", true).expect("search succeeds");
    assert_eq!(
        hits,
        vec![
            (2, String::from("Rust line")),
            (4, String::from("RUST again")),
        ]
    );
    assert_eq!(search_reader(input, "", true).expect("empty query"), vec![]);
}

#[test]
fn follows_unix_grep_exit_codes() {
    assert_eq!(grep_exit_code(5, 0), 0);
    assert_eq!(grep_exit_code(0, 0), 1);
    assert_eq!(grep_exit_code(5, 1), 2);
    assert_eq!(grep_exit_code(0, 2), 2);
}
