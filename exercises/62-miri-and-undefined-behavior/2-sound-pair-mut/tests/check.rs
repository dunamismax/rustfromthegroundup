use x62_2_sound_pair_mut::get_two_mut;

#[test]
fn mutates_two_distinct_elements_and_rejects_aliasing_or_oob() {
    let mut data = [1, 2, 3, 4];
    let (a, b) = get_two_mut(&mut data, 0, 3).expect("distinct in-bounds indices");
    *a += 10;
    *b += 20;
    assert_eq!(data, [11, 2, 3, 24]);

    let (hi, lo) = get_two_mut(&mut data, 2, 1).expect("reversed distinct indices");
    std::mem::swap(hi, lo);
    assert_eq!(data, [11, 3, 2, 24]);

    assert!(
        get_two_mut(&mut data, 1, 1).is_none(),
        "identical indices must return None to prevent aliasing &mut UB"
    );
    assert!(get_two_mut(&mut data, 0, 4).is_none());
    assert!(get_two_mut(&mut data, 9, 0).is_none());
}
