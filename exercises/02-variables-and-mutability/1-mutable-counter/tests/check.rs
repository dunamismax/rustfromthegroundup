use x02_1_mutable_counter::final_count;

#[test]
fn counter_reaches_ten() {
    let got = final_count();
    assert_eq!(
        got, 10,
        "expected 0 + 5 + 7 - 2 = 10, got {got}: double-check each update to the mutable variable"
    );
}
