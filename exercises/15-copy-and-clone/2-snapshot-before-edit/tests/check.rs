use x15_2_snapshot_before_edit::{repeat_borrowed, snapshot_and_append};

#[test]
fn saves_snapshot_before_mutating_draft() {
    let mut draft = String::from("v1");
    let before = snapshot_and_append(&mut draft, "-beta");
    assert_eq!(
        before, "v1",
        "returned snapshot must hold the text before appending"
    );
    assert_eq!(
        draft, "v1-beta",
        "draft must be updated in place with the addition"
    );
}

#[test]
fn repeats_borrowed_slice_without_cloning() {
    assert_eq!(
        repeat_borrowed("ha", 3),
        "hahaha",
        "expected 'ha' repeated 3 times"
    );
    assert_eq!(
        repeat_borrowed("rust", 0),
        "",
        "0 repetitions should produce an empty String"
    );
}
