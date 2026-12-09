use x29_2_generic_holder::Holder;

#[test]
fn holder_stores_updates_and_unwraps_any_type() {
    let mut text = Holder::new(String::from("hello"));
    assert_eq!(text.get(), "hello", "get() should borrow the stored value");

    text.set(String::from("world"));
    assert_eq!(text.get(), "world", "set() should replace the stored value");

    let owned = text.into_inner();
    assert_eq!(owned, "world", "into_inner() should return the owned value");
}

#[test]
fn specialized_i32_method_doubles_value() {
    let mut num = Holder::new(21);
    assert_eq!(num.doubled(), 42, "expected 21 * 2 == 42");

    num.set(-7);
    assert_eq!(num.doubled(), -14, "expected -7 * 2 == -14");
    assert_eq!(num.into_inner(), -7);
}
