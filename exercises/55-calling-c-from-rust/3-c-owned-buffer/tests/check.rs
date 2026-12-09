use x55_3_c_owned_buffer::ascii_upper_via_c;

#[test]
fn uppercases_ascii_and_preserves_other_characters() {
    assert_eq!(
        ascii_upper_via_c("rust 2024!").expect("valid ASCII"),
        "RUST 2024!"
    );
    assert_eq!(ascii_upper_via_c("").expect("empty string"), "");
    assert_eq!(
        ascii_upper_via_c("Already_UPPER-123").expect("mixed input"),
        "ALREADY_UPPER-123"
    );
}

#[test]
fn rejects_interior_nul_bytes() {
    assert!(
        ascii_upper_via_c("bad\0string").is_err(),
        "input with an interior NUL byte must return Err"
    );
}
