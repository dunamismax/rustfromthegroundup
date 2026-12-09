use x13_1_mutate_in_place::{append_tag, double_all};

#[test]
fn appends_bracketed_tag_in_place() {
    let mut title = String::from("Build");
    append_tag(&mut title, "ok");
    assert_eq!(
        title, "Build [ok]",
        "expected 'Build [ok]' after appending tag 'ok'"
    );
    append_tag(&mut title, "v1");
    assert_eq!(
        title, "Build [ok] [v1]",
        "calling append_tag twice should keep extending the same String"
    );
}

#[test]
fn doubles_every_array_element_in_place() {
    let mut nums = [1, -3, 0, 12];
    double_all(&mut nums);
    assert_eq!(
        nums,
        [2, -6, 0, 24],
        "expected every element to be multiplied by 2 in place"
    );
}
