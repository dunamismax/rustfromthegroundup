use x10_1_capacity_headroom::spare_capacity;

#[test]
fn reports_unused_bytes_in_preallocated_buffer() {
    let spare = spare_capacity("Rust", 16);
    assert!(
        spare >= 12,
        "reserving 16 bytes and pushing 4 bytes ('Rust') should leave at least 12 spare bytes, got {spare}"
    );
}

#[test]
fn empty_reserve_and_empty_text_has_zero_spare_bytes() {
    assert_eq!(
        spare_capacity("", 0),
        0,
        "String::with_capacity(0) with empty text should have 0 spare bytes"
    );
}

#[test]
fn counts_utf8_bytes_not_characters() {
    // "café" is 5 UTF-8 bytes, so reserving 5 bytes leaves 0 spare bytes
    // (assuming exact allocation) or at least `cap - 5`.
    let spare_cafe = spare_capacity("café", 10);
    let spare_ascii = spare_capacity("cafe", 10);
    assert_eq!(
        spare_ascii - spare_cafe,
        1,
        "'café' uses 1 more UTF-8 byte than 'cafe', so it should leave 1 fewer spare byte"
    );
}
