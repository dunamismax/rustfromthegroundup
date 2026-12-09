use x55_1_cstring_roundtrip::{decode_first_c_str, encode_c_bytes};

#[test]
fn encodes_valid_text_and_rejects_interior_nul() {
    assert_eq!(
        encode_c_bytes("hello").expect("valid string"),
        b"hello\0",
        "expected NUL terminator appended to bytes"
    );
    assert_eq!(
        encode_c_bytes("").expect("empty string is valid"),
        b"\0",
        "empty C string should be a single NUL byte"
    );
    assert!(
        encode_c_bytes("ab\0cd").is_err(),
        "strings with interior NUL bytes must return Err"
    );
}

#[test]
fn decodes_up_to_first_nul_and_validates_utf8() {
    assert_eq!(
        decode_first_c_str(b"rust\0ignored\0").expect("should stop at first NUL"),
        "rust"
    );
    assert_eq!(
        decode_first_c_str(b"\0trailing").expect("empty C string"),
        ""
    );
    assert!(
        decode_first_c_str(b"missing-nul").is_err(),
        "buffer without any NUL byte must return Err"
    );
    assert!(
        decode_first_c_str(&[0xff, 0xfe, 0x00]).is_err(),
        "invalid UTF-8 before NUL must return Err"
    );
}
