use x62_3_safe_slice_bounds::checked_subslice;

#[test]
fn extracts_valid_subslices_and_handles_overflow_safely() {
    let data = [10, 20, 30, 40, 50];
    assert_eq!(checked_subslice(&data, 1, 3), Some(&[20, 30, 40][..]));
    assert_eq!(checked_subslice(&data, 5, 0), Some(&[][..]));
    assert_eq!(checked_subslice(&data, 4, 2), None);
    assert_eq!(
        checked_subslice(&data, usize::MAX, 1),
        None,
        "must use checked_add so start + len never overflows"
    );
    assert_eq!(checked_subslice(&data, 2, usize::MAX), None);
}
