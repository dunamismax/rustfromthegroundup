use x05_2_sum_of_multiples::sum_multiples_of_3_or_5;

#[test]
fn sums_multiples_inclusively_without_double_counting() {
    assert_eq!(sum_multiples_of_3_or_5(0), 0, "no numbers in 1..=0");
    assert_eq!(
        sum_multiples_of_3_or_5(10),
        33,
        "expected 3 + 5 + 6 + 9 + 10 = 33 (did you use inclusive 1..=limit?)"
    );
    assert_eq!(
        sum_multiples_of_3_or_5(15),
        60,
        "expected 3 + 5 + 6 + 9 + 10 + 12 + 15 = 60 (count 15 only once)"
    );
}
