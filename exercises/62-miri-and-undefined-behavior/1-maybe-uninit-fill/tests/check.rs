use x62_1_maybe_uninit_fill::init_arithmetic_seq;

#[test]
fn initializes_full_sequences_and_empty_array_soundly() {
    assert_eq!(init_arithmetic_seq::<5>(10, 3), [10, 13, 16, 19, 22]);
    assert_eq!(init_arithmetic_seq::<4>(5, -2), [5, 3, 1, -1]);
    assert_eq!(init_arithmetic_seq::<0>(99, 1), []);
}
