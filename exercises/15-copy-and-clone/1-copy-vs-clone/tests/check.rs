use x15_1_copy_vs_clone::{duplicate_pair, fork_with_suffix};

#[test]
fn duplicates_copy_tuple_implicitly() {
    let p = (4, -9);
    assert_eq!(
        duplicate_pair(p),
        ((4, -9), (4, -9)),
        "expected two identical copies of (4, -9)"
    );
    // `p` is Copy so it is still usable here.
    assert_eq!(p.0, 4);
}

#[test]
fn clones_owned_string_into_independent_copy() {
    let (orig, edited) = fork_with_suffix("note", ".txt");
    assert_eq!(orig, "note", "original owned String should stay unmodified");
    assert_eq!(
        edited, "note.txt",
        "cloned String should have the suffix appended"
    );
    assert_ne!(
        orig.as_ptr(),
        edited.as_ptr(),
        "original and clone must live in separate heap allocations"
    );
}
