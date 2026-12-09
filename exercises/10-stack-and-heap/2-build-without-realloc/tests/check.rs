use x10_2_build_without_realloc::repeat_without_realloc;

#[test]
fn repeats_piece_without_triggering_reallocation() {
    let (text, same_cap) = repeat_without_realloc("rust-", 4);
    assert_eq!(
        text, "rust-rust-rust-rust-",
        "expected 'rust-' repeated 4 times"
    );
    assert!(
        same_cap,
        "did you preallocate with String::with_capacity(piece.len() * times)?"
    );
}

#[test]
fn handles_zero_repeats_and_multibyte_utf8() {
    let (empty, same_cap_empty) = repeat_without_realloc("abc", 0);
    assert_eq!(empty, "", "0 repeats should produce an empty String");
    assert!(
        same_cap_empty,
        "0 repeats should keep initial capacity 0 unchanged"
    );

    let (utf8, same_cap_utf8) = repeat_without_realloc("café", 3);
    assert_eq!(utf8, "cafécafécafé");
    assert!(
        same_cap_utf8,
        "piece.len() counts UTF-8 bytes, so piece.len() * times avoids reallocating on UTF-8 text"
    );
}
