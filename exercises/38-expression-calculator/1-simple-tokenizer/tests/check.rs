use x38_1_simple_tokenizer::{Tok, lex_ints};

#[test]
fn tokenizes_multi_digit_integers_and_operators() {
    assert_eq!(
        lex_ints("12 + 34 * 5 - 6 / 2"),
        Ok(vec![
            Tok::Num(12),
            Tok::Plus,
            Tok::Num(34),
            Tok::Star,
            Tok::Num(5),
            Tok::Minus,
            Tok::Num(6),
            Tok::Slash,
            Tok::Num(2),
        ])
    );
    assert_eq!(lex_ints("   "), Ok(Vec::new()));
}

#[test]
fn rejects_unexpected_characters_cleanly() {
    let err = lex_ints("10 + ?").expect_err("expected Err on unknown character");
    assert!(
        err.contains('?'),
        "error message should mention the unexpected character '?': got {err}"
    );
}
