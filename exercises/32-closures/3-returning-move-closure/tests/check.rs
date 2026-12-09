use x32_3_returning_move_closure::{make_greeter, make_multiplier};

#[test]
fn make_multiplier_returns_reusable_closure() {
    let triple = make_multiplier(3);
    assert_eq!(triple(4), 12, "expected 4 * 3 == 12");
    assert_eq!(triple(-5), -15, "expected -5 * 3 == -15");
}

#[test]
fn make_greeter_owns_prefix_and_formats_names() {
    let greet = make_greeter(String::from("Hello"));
    assert_eq!(greet("Ada"), "Hello, Ada!");
    assert_eq!(
        greet("Grace"),
        "Hello, Grace!",
        "returned Fn closure should be callable multiple times"
    );
}
