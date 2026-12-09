use x21_1_shape_area::Shape;

#[test]
fn computes_area_for_each_shape_variant() {
    let circle = Shape::Circle(2.0);
    let expected_circle = std::f64::consts::PI * 4.0;
    assert!(
        (circle.area() - expected_circle).abs() < 1e-9,
        "expected circle of radius 2.0 to have area {expected_circle}, got {}",
        circle.area()
    );

    let rect = Shape::Rectangle {
        width: 5.0,
        height: 3.0,
    };
    assert!(
        (rect.area() - 15.0).abs() < 1e-9,
        "expected 5x3 rectangle area to be 15.0, got {}",
        rect.area()
    );

    let square = Shape::Square(4.0);
    assert!(
        (square.area() - 16.0).abs() < 1e-9,
        "expected 4x4 square area to be 16.0, got {}",
        square.area()
    );
}

#[test]
fn returns_kind_label_for_each_variant() {
    assert_eq!(Shape::Circle(1.0).kind(), "circle");
    assert_eq!(
        Shape::Rectangle {
            width: 1.0,
            height: 2.0
        }
        .kind(),
        "rectangle"
    );
    assert_eq!(Shape::Square(3.0).kind(), "square");
}
