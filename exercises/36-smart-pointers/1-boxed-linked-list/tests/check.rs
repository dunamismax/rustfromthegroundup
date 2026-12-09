use x36_1_boxed_linked_list::List;

#[test]
fn empty_list_has_zero_sum_and_empty_vec() {
    let empty = List::Nil;
    assert_eq!(empty.sum(), 0, "empty List::Nil should sum to 0");
    assert_eq!(empty.to_vec(), Vec::<i32>::new());
}

#[test]
fn push_front_builds_list_and_computes_sum_and_vec() {
    let list = List::Nil.push_front(30).push_front(20).push_front(10);
    assert_eq!(
        list.to_vec(),
        vec![10, 20, 30],
        "push_front should prepend values in order"
    );
    assert_eq!(list.sum(), 60, "expected 10 + 20 + 30 == 60");
}
