use x29_1_generic_functions::{last_item, swap_tuple};

#[test]
fn last_item_works_for_multiple_types_and_empty_slices() {
    let nums = [10, 20, 30];
    assert_eq!(
        last_item(&nums),
        Some(&30),
        "expected Some(&30) for [10, 20, 30]"
    );

    let words = ["one", "two"];
    assert_eq!(
        last_item(&words),
        Some(&"two"),
        "expected Some(&\"two\") for [\"one\", \"two\"]"
    );

    let empty: [i32; 0] = [];
    assert_eq!(last_item(&empty), None, "expected None for an empty slice");
}

#[test]
fn swap_tuple_handles_distinct_and_owned_types() {
    assert_eq!(
        swap_tuple((42_i32, "answer")),
        ("answer", 42_i32),
        "expected elements of different types to be swapped"
    );

    let swapped = swap_tuple((String::from("left"), true));
    assert_eq!(
        swapped,
        (true, String::from("left")),
        "swap_tuple should move owned values without needing Clone"
    );
}
