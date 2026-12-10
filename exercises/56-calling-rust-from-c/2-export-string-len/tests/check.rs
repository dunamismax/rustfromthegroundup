use std::ffi::{CString, c_char};
use std::ptr;

use x56_2_export_string_len::rust_char_count;

#[test]
fn counts_ascii_and_multibyte_utf8_characters() {
    let ascii = CString::new("hello").expect("valid C string");
    let mut count = 0_usize;
    // SAFETY: Both pointers are valid and aligned.
    assert_eq!(
        unsafe { rust_char_count(ascii.as_ptr(), &raw mut count) },
        0
    );
    assert_eq!(count, 5);

    // "caf\u{00e9}" is 5 UTF-8 bytes but 4 Unicode scalar values.
    let utf8 = CString::new("caf\u{00e9}").expect("valid C string");
    // SAFETY: Both pointers are valid and aligned.
    assert_eq!(unsafe { rust_char_count(utf8.as_ptr(), &raw mut count) }, 0);
    assert_eq!(
        count, 4,
        "expected Unicode scalar count (4), not byte length (5)"
    );
}

#[test]
fn handles_null_and_invalid_utf8() {
    let sample = CString::new("ok").expect("valid C string");
    let mut count = 0_usize;
    // SAFETY: NULL pointers are handled explicitly.
    assert_eq!(unsafe { rust_char_count(ptr::null(), &raw mut count) }, -1);
    assert_eq!(
        unsafe { rust_char_count(sample.as_ptr(), ptr::null_mut()) },
        -1
    );

    let bad: [u8; 3] = [0xff, 0x80, 0x00];
    // SAFETY: `bad` is NUL-terminated and `&raw mut count` is valid.
    assert_eq!(
        unsafe { rust_char_count(bad.as_ptr().cast::<c_char>(), &raw mut count) },
        -2,
        "invalid UTF-8 must return -2"
    );
}
