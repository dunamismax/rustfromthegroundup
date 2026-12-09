use x08_1_swap_and_order::{order_pair, swap_pair};

#[test]
fn swaps_tuple_elements() {
    assert_eq!(
        swap_pair((3, 9)),
        (9, 3),
        "expected (3, 9) swapped to (9, 3)"
    );
    assert_eq!(
        swap_pair((-4, 0)),
        (0, -4),
        "expected (-4, 0) swapped to (0, -4)"
    );
    assert_eq!(
        swap_pair((7, 7)),
        (7, 7),
        "equal values stay equal when swapped"
    );
}

#[test]
fn orders_tuple_ascending() {
    assert_eq!(
        order_pair((9, 3)),
        (3, 9),
        "expected (9, 3) ordered as (3, 9)"
    );
    assert_eq!(
        order_pair((2, 8)),
        (2, 8),
        "already-ordered pair (2, 8) should remain (2, 8)"
    );
    assert_eq!(
        order_pair((-1, -10)),
        (-10, -1),
        "negative numbers should also be ordered smallest first"
    );
}
