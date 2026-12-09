use x34_2_enumerate_and_zip::{numbered_list, pair_scores};

#[test]
fn numbered_list_uses_one_based_indices() {
    assert_eq!(
        numbered_list(&["plan", "code", "test"]),
        vec![
            String::from("1. plan"),
            String::from("2. code"),
            String::from("3. test"),
        ]
    );
    assert_eq!(numbered_list(&[]), Vec::<String>::new());
}

#[test]
fn pair_scores_zips_and_stops_at_shorter_slice() {
    assert_eq!(
        pair_scores(&["Ada", "Grace", "Lin"], &[98, 95]),
        vec![String::from("Ada: 98"), String::from("Grace: 95")],
        "zip should stop when the shorter slice ends"
    );
    assert_eq!(pair_scores(&[], &[100]), Vec::<String>::new());
}
