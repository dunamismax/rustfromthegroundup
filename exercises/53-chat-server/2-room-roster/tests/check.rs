use x53_2_room_roster::Roster;

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn roster_is_send_and_sync() {
    assert_send_sync::<Roster>();
}

#[test]
fn join_rename_duplicate_check_and_leave_work() {
    let roster = Roster::new();
    assert_eq!(roster.join(1), "guest-1");
    assert_eq!(roster.join(2), "guest-2");

    assert_eq!(roster.rename(1, "Ada"), Ok("guest-1".to_string()));
    assert!(
        roster.rename(2, "ada").is_err(),
        "case-insensitive duplicate nickname 'ada' must be rejected"
    );
    assert_eq!(roster.rename(2, "Bob"), Ok("guest-2".to_string()));
    assert_eq!(
        roster.rename(1, "ADA"),
        Ok("Ada".to_string()),
        "a user should be allowed to change the casing of their own nickname"
    );
    assert_eq!(roster.online(), vec!["ADA", "Bob"]);

    assert_eq!(roster.leave(1), Some("ADA".to_string()));
    assert_eq!(roster.leave(99), None);
    assert_eq!(roster.online(), vec!["Bob"]);
}
