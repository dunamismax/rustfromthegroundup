use x03_2_safe_byte_add::{clamped_add, wrapped_add};

#[test]
fn clamped_add_saturates_at_255() {
    assert_eq!(clamped_add(10, 5), 15, "10 + 5 fits in u8 without clamping");
    assert_eq!(
        clamped_add(250, 20),
        255,
        "250 + 20 exceeds 255 and should saturate at 255 (use saturating_add)"
    );
}

#[test]
fn wrapped_add_wraps_modulo_256() {
    assert_eq!(wrapped_add(10, 5), 15, "10 + 5 fits in u8 without wrapping");
    assert_eq!(
        wrapped_add(250, 20),
        14,
        "250 + 20 = 270; wrapping modulo 256 gives 14 (use wrapping_add)"
    );
}
