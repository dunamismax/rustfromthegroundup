use x54_2_unsafe_fn_wrapper::{get_checked_copy, get_unchecked_copy};

#[test]
fn checked_copy_returns_some_in_bounds_and_none_out_of_bounds() {
    let values = [11, 22, 33, 44];
    assert_eq!(
        get_checked_copy(&values, 0),
        Some(11),
        "index 0 should return Some(11)"
    );
    assert_eq!(
        get_checked_copy(&values, 3),
        Some(44),
        "last index should return Some(44)"
    );
    assert_eq!(
        get_checked_copy(&values, 4),
        None,
        "index == len must return None without panicking or UB"
    );
    assert_eq!(
        get_checked_copy(&[], 0),
        None,
        "empty slice must always return None"
    );
}

#[test]
fn unchecked_copy_reads_valid_indices() {
    let values = [100, 200, 300];
    // SAFETY: 0 and 2 are both strictly less than `values.len()` (3).
    let first = unsafe { get_unchecked_copy(&values, 0) };
    // SAFETY: 2 is strictly less than `values.len()` (3).
    let last = unsafe { get_unchecked_copy(&values, 2) };
    assert_eq!(first, 100);
    assert_eq!(last, 300);
}
