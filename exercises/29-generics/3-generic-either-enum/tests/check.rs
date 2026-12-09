use x29_3_generic_either_enum::Either;

#[test]
fn reports_left_and_right_variants_correctly() {
    let left: Either<i32, &str> = Either::Left(10);
    assert!(
        left.is_left(),
        "Either::Left should return is_left() == true"
    );
    assert!(
        !left.is_right(),
        "Either::Left should return is_right() == false"
    );

    let right: Either<i32, &str> = Either::Right("ok");
    assert!(
        !right.is_left(),
        "Either::Right should return is_left() == false"
    );
    assert!(
        right.is_right(),
        "Either::Right should return is_right() == true"
    );
}

#[test]
fn swap_flips_variant_and_type_parameters() {
    let left: Either<String, u32> = Either::Left(String::from("tag"));
    let swapped = left.swap();
    match swapped {
        Either::Right(val) => assert_eq!(val, "tag", "Left(val) should become Right(val)"),
        Either::Left(_) => panic!("expected Either::Right after swapping Left"),
    }

    let right: Either<String, u32> = Either::Right(77);
    let swapped_back = right.swap();
    match swapped_back {
        Either::Left(val) => assert_eq!(val, 77, "Right(val) should become Left(val)"),
        Either::Right(_) => panic!("expected Either::Left after swapping Right"),
    }
}
