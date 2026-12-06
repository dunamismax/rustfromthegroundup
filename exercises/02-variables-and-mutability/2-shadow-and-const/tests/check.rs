use x02_2_shadow_and_const::total_points;

#[test]
fn total_points_is_250() {
    let got = total_points();
    assert_eq!(
        got, 250,
        "expected (25 + 100) * 2 = 250, got {got}: add BONUS first, then multiply the shadowed total by 2"
    );
}
