use x26_1_destructure_and_nest::{Coords, Pin, describe_pin};

#[test]
fn matches_nested_origin_and_coordinates() {
    assert_eq!(
        describe_pin(&Pin::Home(Coords { x: 0, y: 0 })),
        "home at origin",
        "expected special case when Home is at (0, 0)"
    );
    assert_eq!(
        describe_pin(&Pin::Home(Coords { x: 3, y: -4 })),
        "home at (3, -4)",
        "expected coordinates formatted as (x, y)"
    );
    assert_eq!(
        describe_pin(&Pin::Work {
            label: String::from("Lab"),
            at: Coords { x: 10, y: 20 },
        }),
        "work 'Lab' at (10, 20)",
        "expected nested Work variant destructured with label and coordinates"
    );
}
