use x10_3_stack_size_check::{array_of_four_i32_bytes, string_header_words};

#[test]
fn reports_exact_stack_sizes() {
    assert_eq!(
        array_of_four_i32_bytes(),
        16,
        "four 4-byte i32 values occupy 16 bytes on the stack"
    );
    assert_eq!(
        string_header_words(),
        3,
        "a String stack header holds 3 words: ptr, len, and cap"
    );
}
