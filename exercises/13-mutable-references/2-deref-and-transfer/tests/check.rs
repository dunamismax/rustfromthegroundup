use x13_2_deref_and_transfer::{increment_capped, transfer};

#[test]
fn increments_up_to_cap_and_stops() {
    let mut count = 2_u32;
    assert!(
        increment_capped(&mut count, 4),
        "expected true when counter (2) is below max_value (4)"
    );
    assert_eq!(count, 3, "counter should have incremented from 2 to 3");
    assert!(
        increment_capped(&mut count, 4),
        "expected true when counter (3) is below max_value (4)"
    );
    assert_eq!(count, 4, "counter should have incremented from 3 to 4");
    assert!(
        !increment_capped(&mut count, 4),
        "expected false once counter reaches max_value (4)"
    );
    assert_eq!(count, 4, "counter should remain capped at 4");
}

#[test]
fn transfers_between_two_distinct_mutable_balances() {
    let mut checking = 100;
    let mut savings = 25;
    assert!(
        transfer(&mut checking, &mut savings, 40),
        "transferring 40 from 100 should succeed"
    );
    assert_eq!(checking, 60, "checking should drop from 100 to 60");
    assert_eq!(savings, 65, "savings should rise from 25 to 65");

    assert!(
        !transfer(&mut checking, &mut savings, 100),
        "transferring more than checking holds (60) must fail"
    );
    assert!(
        !transfer(&mut checking, &mut savings, 0),
        "transferring 0 must return false"
    );
    assert_eq!(
        (checking, savings),
        (60, 65),
        "failed transfers must leave both balances unchanged"
    );
}
