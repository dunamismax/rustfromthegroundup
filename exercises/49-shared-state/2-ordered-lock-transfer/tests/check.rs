use x49_2_ordered_lock_transfer::run_transfers;

#[test]
fn opposite_direction_transfers_never_deadlock_and_conserve_total() {
    let initial = [500, 500, 500];
    let mut transfers = Vec::new();
    for _ in 0..50 {
        transfers.push((0, 1, 5));
        transfers.push((1, 0, 5));
        transfers.push((1, 2, 3));
        transfers.push((2, 1, 3));
    }

    let final_balances = run_transfers(&initial, &transfers);
    assert_eq!(
        final_balances.iter().sum::<u64>(),
        1_500,
        "total balance across all accounts must be strictly conserved"
    );
    assert_eq!(
        final_balances,
        vec![500, 500, 500],
        "equal opposite-direction transfers should leave balances unchanged"
    );
}

#[test]
fn ignores_overdrafts_self_transfers_and_out_of_bounds() {
    let initial = [20, 10];
    let transfers = vec![
        (0, 0, 5),  // self-transfer: ignore
        (0, 5, 5),  // out-of-bounds: ignore
        (1, 0, 50), // overdraft: ignore
        (0, 1, 15), // valid: [5, 25]
    ];
    assert_eq!(
        run_transfers(&initial, &transfers),
        vec![5, 25],
        "expected only the valid transfer (0 -> 1 of 15) to apply"
    );
}
