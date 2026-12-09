use x36_2_rc_refcell_shared_log::SharedLog;

#[test]
fn shared_handles_mutate_same_log_and_track_strong_count() {
    let main_log = SharedLog::empty();
    assert_eq!(main_log.owner_count(), 1);
    assert_eq!(main_log.snapshot(), Vec::<String>::new());

    {
        let worker_a = main_log.share();
        let worker_b = main_log.share();
        assert_eq!(
            main_log.owner_count(),
            3,
            "sharing twice should raise Rc::strong_count to 3"
        );

        worker_a.push("step 1");
        worker_b.push("step 2");
        main_log.push("step 3");
    }

    assert_eq!(
        main_log.owner_count(),
        1,
        "dropping shared handles should reduce strong_count back to 1"
    );
    assert_eq!(
        main_log.snapshot(),
        vec![
            String::from("step 1"),
            String::from("step 2"),
            String::from("step 3"),
        ],
        "entries pushed through any shared handle should appear in order"
    );
}
