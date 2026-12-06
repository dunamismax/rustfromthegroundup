use x04_1_rectangle_math::{rectangle_area, rectangle_perimeter};

#[test]
fn computes_area_and_perimeter() {
    assert_eq!(
        rectangle_area(5, 3),
        15,
        "expected area of 5 x 3 rectangle to be 15"
    );
    assert_eq!(
        rectangle_area(10, 0),
        0,
        "expected area of 10 x 0 rectangle to be 0"
    );
    assert_eq!(
        rectangle_perimeter(5, 3),
        16,
        "expected perimeter of 5 x 3 rectangle to be 2 * (5 + 3) = 16"
    );
    assert_eq!(
        rectangle_perimeter(7, 7),
        28,
        "expected perimeter of 7 x 7 square to be 28"
    );
}
