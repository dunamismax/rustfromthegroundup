use x19_3_debug_formatting::{SensorReading, format_compact, format_pretty};

#[test]
fn formats_compact_debug_on_one_line() {
    let reading = SensorReading {
        label: String::from("boiler"),
        celsius: 84,
    };
    assert_eq!(
        format_compact(&reading),
        "SensorReading { label: \"boiler\", celsius: 84 }",
        "expected single-line `{{:?}}` debug format"
    );
}

#[test]
fn formats_pretty_debug_across_multiple_lines() {
    let reading = SensorReading {
        label: String::from("attic"),
        celsius: 21,
    };
    let expected = "SensorReading {\n    label: \"attic\",\n    celsius: 21,\n}";
    assert_eq!(
        format_pretty(&reading),
        expected,
        "expected multi-line `{{:#?}}` pretty debug format"
    );
}
