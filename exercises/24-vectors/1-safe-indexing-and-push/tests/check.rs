use x24_1_safe_indexing_and_push::{evens_up_to, get_or_default};

#[test]
fn builds_even_numbers_inclusively() {
    assert_eq!(
        evens_up_to(6),
        vec![0, 2, 4, 6],
        "expected evens from 0 through 6 inclusive"
    );
    assert_eq!(
        evens_up_to(5),
        vec![0, 2, 4],
        "expected evens up to 5 to stop at 4"
    );
    assert_eq!(
        evens_up_to(0),
        vec![0],
        "0 is even and should be included when limit is 0"
    );
}

#[test]
fn returns_element_or_default_without_panicking() {
    let data = [10, 20, 30];
    assert_eq!(get_or_default(&data, 1, -1), 20);
    assert_eq!(
        get_or_default(&data, 10, -1),
        -1,
        "out-of-bounds index should return default -1"
    );
    assert_eq!(
        get_or_default(&[], 0, 99),
        99,
        "empty slice should return default 99"
    );
}
