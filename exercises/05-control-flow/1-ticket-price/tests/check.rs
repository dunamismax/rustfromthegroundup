use x05_1_ticket_price::ticket_price;

#[test]
fn prices_each_age_tier_and_boundaries() {
    assert_eq!(ticket_price(5), 8, "age 5 is under 12 and should pay 8");
    assert_eq!(ticket_price(11), 8, "age 11 is under 12 and should pay 8");
    assert_eq!(
        ticket_price(12),
        15,
        "age 12 is the start of the 12..=64 tier (15)"
    );
    assert_eq!(
        ticket_price(64),
        15,
        "age 64 is still in the 12..=64 tier (15)"
    );
    assert_eq!(
        ticket_price(65),
        10,
        "age 65 is the start of the senior tier (10)"
    );
    assert_eq!(ticket_price(80), 10, "age 80 should pay 10");
}
