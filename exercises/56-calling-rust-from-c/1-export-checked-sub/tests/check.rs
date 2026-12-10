use std::ptr;

use x56_1_export_checked_sub::rust_sub_checked;

#[test]
fn subtracts_valid_values_and_reports_null_or_overflow() {
    let mut out = 999_i64;
    // SAFETY: `&raw mut out` is valid, aligned writable storage for `i64`.
    assert_eq!(
        unsafe { rust_sub_checked(50, 8, &raw mut out) },
        0,
        "valid subtraction should return 0"
    );
    assert_eq!(out, 42);

    // SAFETY: NULL is handled explicitly by returning -1.
    assert_eq!(
        unsafe { rust_sub_checked(10, 5, ptr::null_mut()) },
        -1,
        "NULL out pointer must return -1"
    );

    out = 123;
    // SAFETY: `&raw mut out` is valid, aligned writable storage for `i64`.
    assert_eq!(
        unsafe { rust_sub_checked(i64::MIN, 1, &raw mut out) },
        -2,
        "signed underflow must return -2"
    );
    assert_eq!(out, 123, "overflow must not overwrite *out");
}
