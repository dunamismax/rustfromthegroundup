use x32_1_apply_and_filter::{keep_if, map_i32};

#[test]
fn map_i32_applies_capturing_closure_to_each_element() {
    let bonus = 10;
    assert_eq!(
        map_i32(&[1, 2, 3], |x| x * 2 + bonus),
        vec![12, 14, 16],
        "expected each element to be transformed by `x * 2 + bonus`"
    );
    assert_eq!(map_i32(&[], |x| x + 1), Vec::<i32>::new());
}

#[test]
fn keep_if_filters_elements_preserving_order() {
    let min = 5;
    assert_eq!(
        keep_if(&[2, 8, 5, 1, 9, 4], |x| x >= min),
        vec![8, 5, 9],
        "expected elements >= 5 in original order"
    );
    assert_eq!(keep_if(&[1, 2, 3], |x| x > 10), Vec::<i32>::new());
}
