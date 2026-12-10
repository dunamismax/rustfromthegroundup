use x60_1_stderr_logger::{LogLevel, write_log_line};

#[test]
fn writes_when_level_meets_or_exceeds_minimum() {
    let mut buf = Vec::new();
    let wrote_info = write_log_line(&mut buf, LogLevel::Info, LogLevel::Info, "booted")
        .expect("write to Vec cannot fail");
    let wrote_err = write_log_line(&mut buf, LogLevel::Error, LogLevel::Info, "disk full")
        .expect("write to Vec cannot fail");

    assert!(wrote_info, "Info should be written when min_level is Info");
    assert!(wrote_err, "Error should be written when min_level is Info");
    let text = String::from_utf8(buf).expect("UTF-8");
    assert_eq!(text, "[INFO] booted\n[ERROR] disk full\n");
}

#[test]
fn skips_messages_below_minimum_level() {
    let mut buf = Vec::new();
    let wrote = write_log_line(&mut buf, LogLevel::Debug, LogLevel::Info, "trace detail")
        .expect("write to Vec cannot fail");
    assert!(!wrote, "Debug must be skipped when min_level is Info");
    assert!(buf.is_empty(), "skipped log must write zero bytes");
}
