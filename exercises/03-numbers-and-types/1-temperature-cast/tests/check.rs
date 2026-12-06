use x03_1_temperature_cast::celsius_to_fahrenheit;

fn assert_close(actual: f64, expected: f64, input: i32) {
    let diff = (actual - expected).abs();
    assert!(
        diff < 1e-9,
        "for {input} C, expected {expected} F, got {actual} F (check that you converted to f64 before dividing by 5.0)"
    );
}

#[test]
fn converts_freezing_boiling_and_negative_temperatures() {
    assert_close(celsius_to_fahrenheit(0), 32.0, 0);
    assert_close(celsius_to_fahrenheit(100), 212.0, 100);
    assert_close(celsius_to_fahrenheit(-40), -40.0, -40);
    assert_close(celsius_to_fahrenheit(25), 77.0, 25);
}
