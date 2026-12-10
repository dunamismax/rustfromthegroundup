use std::ffi::{CStr, CString, c_char};
use std::ptr;

use x56_3_export_alloc_free::{rust_drop_pair, rust_join_pair};

#[test]
fn joins_pair_and_frees_cleanly() {
    let left = CString::new("host").expect("valid C string");
    let right = CString::new("8080").expect("valid C string");

    // SAFETY: Both pointers are valid NUL-terminated C strings.
    let raw = unsafe { rust_join_pair(left.as_ptr(), right.as_ptr()) };
    assert!(!raw.is_null(), "expected non-null joined string");

    // SAFETY: `raw` is a valid NUL-terminated string from `rust_join_pair`.
    let joined = unsafe { CStr::from_ptr(raw) }
        .to_str()
        .expect("joined string should be valid UTF-8")
        .to_string();
    assert_eq!(joined, "host:8080");

    // SAFETY: `raw` came from `rust_join_pair` and is freed once here.
    unsafe { rust_drop_pair(raw) };
}

#[test]
fn handles_null_and_invalid_utf8_safely() {
    let ok = CString::new("ok").expect("valid C string");
    let bad: [u8; 2] = [0xff, 0x00];

    // SAFETY: NULL pointers are handled explicitly.
    assert!(unsafe { rust_join_pair(ptr::null(), ok.as_ptr()) }.is_null());
    assert!(unsafe { rust_join_pair(ok.as_ptr(), ptr::null()) }.is_null());

    // SAFETY: `bad` is NUL-terminated.
    assert!(unsafe { rust_join_pair(bad.as_ptr().cast::<c_char>(), ok.as_ptr()) }.is_null());

    // SAFETY: Freeing NULL is explicitly a safe no-op.
    unsafe { rust_drop_pair(ptr::null_mut()) };
}
