use x04_2_block_expression::checkout_total;

#[test]
fn computes_discounted_checkout_total() {
    assert_eq!(
        checkout_total(2000, 300, 136),
        1836,
        "expected (2000 - 300) + 136 = 1836"
    );
    assert_eq!(
        checkout_total(500, 0, 40),
        540,
        "expected (500 - 0) + 40 = 540"
    );
}
