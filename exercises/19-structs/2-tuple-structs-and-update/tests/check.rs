use x19_2_tuple_structs_and_update::{Pixel, Rgb, is_grayscale, move_pixel};

#[test]
fn moves_pixel_and_preserves_color() {
    let start = Pixel {
        x: 4,
        y: 9,
        color: Rgb(12, 34, 56),
    };
    let moved = move_pixel(start, -3, 15);
    assert_eq!(moved.x, -3, "expected moved pixel x to be -3");
    assert_eq!(moved.y, 15, "expected moved pixel y to be 15");
    assert_eq!(
        (moved.color.0, moved.color.1, moved.color.2),
        (12, 34, 56),
        "expected struct update syntax to preserve the original Rgb color"
    );
}

#[test]
fn detects_grayscale_colors() {
    assert!(
        is_grayscale(&Rgb(128, 128, 128)),
        "equal channels (128, 128, 128) should be grayscale"
    );
    assert!(
        is_grayscale(&Rgb(0, 0, 0)),
        "black (0, 0, 0) should be grayscale"
    );
    assert!(
        !is_grayscale(&Rgb(128, 128, 129)),
        "differing blue channel should not be grayscale"
    );
}
