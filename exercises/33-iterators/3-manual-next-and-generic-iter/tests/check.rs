use x33_3_manual_next_and_generic_iter::{count_manual, first_two};

#[test]
fn first_two_pulls_up_to_two_items_from_any_iterator() {
    assert_eq!(first_two(10..15), (Some(10), Some(11)));
    assert_eq!(first_two([99].into_iter()), (Some(99), None));
    assert_eq!(first_two(0..0), (None, None));

    let words = ["alpha", "beta", "gamma"];
    assert_eq!(first_two(words.iter()), (Some(&"alpha"), Some(&"beta")));
}

#[test]
fn count_manual_counts_all_yielded_items() {
    assert_eq!(count_manual(0..5), 5);
    assert_eq!(count_manual(1..=3), 3);
    assert_eq!(count_manual(5..5), 0);
    assert_eq!(count_manual("rust".chars()), 4);
}
