use x26_3_matches_macro::{Token, is_positive_number, is_punctuation};

#[test]
fn detects_punctuation_tokens() {
    assert!(is_punctuation(&Token::Comma));
    assert!(is_punctuation(&Token::Semicolon));
    assert!(!is_punctuation(&Token::Number(5)));
    assert!(!is_punctuation(&Token::Word(String::from("hi"))));
}

#[test]
fn detects_strictly_positive_numbers() {
    assert!(is_positive_number(&Token::Number(1)));
    assert!(is_positive_number(&Token::Number(42)));
    assert!(
        !is_positive_number(&Token::Number(0)),
        "0 is not strictly positive"
    );
    assert!(
        !is_positive_number(&Token::Number(-3)),
        "negative numbers should return false"
    );
    assert!(!is_positive_number(&Token::Comma));
}
