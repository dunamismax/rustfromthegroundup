use x30_1_define_and_implement_trait::{Measurable, Rectangle, Square};

#[test]
fn rectangle_computes_area_and_uses_default_label() {
    let rect = Rectangle {
        width: 4.0,
        height: 2.5,
    };
    assert!(
        (rect.area() - 10.0).abs() < 1e-9,
        "expected Rectangle(4.0 x 2.5) area to be 10.0"
    );
    assert_eq!(
        rect.label(),
        "area = 10.0",
        "Rectangle should inherit Measurable::label()'s default format"
    );
}

#[test]
fn square_computes_area_and_overrides_label() {
    let sq = Square { side: 3.0 };
    assert!(
        (sq.area() - 9.0).abs() < 1e-9,
        "expected Square(3.0) area to be 9.0"
    );
    assert_eq!(
        sq.label(),
        "square (3.0x3.0) = 9.0",
        "Square should override Measurable::label()"
    );
}
