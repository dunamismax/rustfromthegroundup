use x34_1_filter_map_collect::{long_uppercase, squares_of_evens};

#[test]
fn squares_of_evens_filters_and_squares() {
    assert_eq!(
        squares_of_evens(&[1, 2, 3, 4, -6, 5]),
        vec![4, 16, 36],
        "expected squares of 2, 4, and -6"
    );
    assert_eq!(squares_of_evens(&[1, 3, 5]), Vec::<i32>::new());
    assert_eq!(squares_of_evens(&[]), Vec::<i32>::new());
}

#[test]
fn long_uppercase_filters_by_min_len_and_uppercases() {
    assert_eq!(
        long_uppercase(&["go", "rust", "c", "cargo"], 4),
        vec![String::from("RUST"), String::from("CARGO")],
        "expected only words with len >= 4 uppercased"
    );
    assert_eq!(long_uppercase(&["hi"], 5), Vec::<String>::new());
}
