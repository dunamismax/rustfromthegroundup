use x64_3_kv_protocol_parser::{Command, parse_command};

#[test]
fn parses_valid_commands_case_insensitively() {
    assert_eq!(parse_command("ping\r\n"), Ok(Command::Ping));
    assert_eq!(parse_command("STATS\n"), Ok(Command::Stats));
    assert_eq!(parse_command("Quit"), Ok(Command::Quit));
    assert_eq!(
        parse_command("get user:1\r\n"),
        Ok(Command::Get("user:1".to_string()))
    );
    assert_eq!(
        parse_command("DEL user:1"),
        Ok(Command::Del("user:1".to_string()))
    );
    assert_eq!(
        parse_command("SET motto Fearless concurrency in Rust\r\n"),
        Ok(Command::Set {
            key: "motto".to_string(),
            value: "Fearless concurrency in Rust".to_string(),
        })
    );
}

#[test]
fn rejects_malformed_commands_with_clear_errors() {
    for bad in [
        "",
        "   \r\n",
        "PING extra",
        "GET",
        "GET two keys",
        "DEL",
        "SET onlykey",
        "SET  leading-space-key",
        "FLUSHALL",
    ] {
        assert!(
            parse_command(bad).is_err(),
            "expected malformed line {bad:?} to return Err"
        );
    }
}
