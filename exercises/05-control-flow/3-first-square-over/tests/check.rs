use x05_3_first_square_over::first_square_root_over;

#[test]
fn finds_smallest_n_whose_square_exceeds_target() {
    assert_eq!(first_square_root_over(0), 1, "1 * 1 = 1 > 0");
    assert_eq!(
        first_square_root_over(16),
        5,
        "4 * 4 = 16 is not strictly greater than 16, so the answer is 5 (5 * 5 = 25)"
    );
    assert_eq!(
        first_square_root_over(20),
        5,
        "4 * 4 = 16 <= 20, while 5 * 5 = 25 > 20"
    );
    assert_eq!(first_square_root_over(99), 10, "10 * 10 = 100 > 99");
}
