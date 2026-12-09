use x54_1_split_three_mut::split_three_mut;

#[test]
fn splits_into_three_disjoint_parts() {
    let mut data = [1, 2, 3, 4, 5, 6];
    let (a, b, c) = split_three_mut(&mut data, 2, 4).expect("valid split bounds");
    assert_eq!(a, &mut [1, 2]);
    assert_eq!(b, &mut [3, 4]);
    assert_eq!(c, &mut [5, 6]);

    a[0] = 10;
    b[1] = 40;
    c[1] = 60;
    assert_eq!(
        data,
        [10, 2, 3, 40, 5, 60],
        "mutating each sub-slice should update the original slice in place"
    );
}

#[test]
fn handles_boundary_and_empty_slices() {
    let mut data = [7, 8, 9];
    let (a, b, c) = split_three_mut(&mut data, 0, 0).expect("0, 0 is valid");
    assert!(a.is_empty());
    assert!(b.is_empty());
    assert_eq!(c, &mut [7, 8, 9]);

    let (a, b, c) = split_three_mut(&mut data, 3, 3).expect("len, len is valid");
    assert_eq!(a, &mut [7, 8, 9]);
    assert!(b.is_empty());
    assert!(c.is_empty());

    let mut empty: [i32; 0] = [];
    let (a, b, c) = split_three_mut(&mut empty, 0, 0).expect("empty slice at 0, 0 is valid");
    assert!(a.is_empty() && b.is_empty() && c.is_empty());
}

#[test]
fn rejects_out_of_order_or_out_of_bounds_indices() {
    let mut data = [1, 2, 3];
    assert!(
        split_three_mut(&mut data, 2, 1).is_none(),
        "expected None when first > second"
    );
    assert!(
        split_three_mut(&mut data, 1, 4).is_none(),
        "expected None when second > len"
    );
    assert!(
        split_three_mut(&mut data, 4, 4).is_none(),
        "expected None when both indices exceed len"
    );
}
