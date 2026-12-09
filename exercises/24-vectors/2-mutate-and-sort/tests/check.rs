use x24_2_mutate_and_sort::{scale_in_place, sorted_copy};

#[test]
fn scales_elements_in_place() {
    let mut nums = vec![2, -3, 5];
    scale_in_place(&mut nums, 4);
    assert_eq!(
        nums,
        vec![8, -12, 20],
        "expected every element to be multiplied by 4 in place"
    );
}

#[test]
fn returns_sorted_copy_without_mutating_input() {
    let original = [9, 1, 5, 3];
    let sorted = sorted_copy(&original);
    assert_eq!(
        sorted,
        vec![1, 3, 5, 9],
        "expected ascending sorted copy [1, 3, 5, 9]"
    );
    assert_eq!(
        original,
        [9, 1, 5, 3],
        "original slice should stay unchanged"
    );
}
