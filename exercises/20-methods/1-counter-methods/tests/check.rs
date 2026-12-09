use x20_1_counter_methods::Counter;

#[test]
fn constructs_and_reads_initial_value() {
    let c = Counter::new(10);
    assert_eq!(c.value(), 10, "expected Counter::new(10).value() to be 10");
}

#[test]
fn increments_and_adds_in_place() {
    let mut c = Counter::new(0);
    c.increment();
    c.increment();
    assert_eq!(
        c.value(),
        2,
        "expected value to be 2 after calling increment() twice"
    );

    c.add(5);
    assert_eq!(c.value(), 7, "expected value to be 7 after add(5)");

    c.add(-10);
    assert_eq!(c.value(), -3, "expected value to be -3 after add(-10)");
}
