use x40_3_anyhow_context::total_timeout_ms;

#[test]
fn computes_total_timeout() {
    let cfg = "# comment\nretries = 4\ndelay_ms = 250\n";
    assert_eq!(total_timeout_ms(cfg).expect("valid config"), 1_000);
}

#[test]
fn missing_key_includes_key_name() {
    let err = total_timeout_ms("retries = 3\n").expect_err("missing delay_ms must fail");
    assert!(
        err.to_string().contains("delay_ms"),
        "error should name missing key 'delay_ms', got: {err:#}"
    );
}

#[test]
fn invalid_number_preserves_context_and_source() {
    let err = total_timeout_ms("retries = 3\ndelay_ms = fast\n")
        .expect_err("non-numeric delay_ms must fail");
    let full = format!("{err:#}");
    assert!(
        full.contains("delay_ms"),
        "context should mention 'delay_ms', got: {full}"
    );
    assert!(
        err.chain().count() >= 2,
        "use .with_context(...) so the underlying ParseIntError stays in the chain"
    );
}

#[test]
fn rejects_zero_retries_and_overflow() {
    let zero =
        total_timeout_ms("retries = 0\ndelay_ms = 100\n").expect_err("zero retries must fail");
    assert!(zero.to_string().contains("at least 1"));

    let overflow = format!("retries = {}\ndelay_ms = 2\n", u64::MAX);
    assert!(
        total_timeout_ms(&overflow).is_err(),
        "overflowing multiplication must return Err instead of panicking"
    );
}
