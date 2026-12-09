use x23_1_parse_and_validate::{parse_host_port, parse_port};

#[test]
fn parses_valid_ports_and_rejects_zero_or_garbage() {
    assert_eq!(parse_port("8080"), Ok(8080), "expected Ok(8080)");
    assert_eq!(
        parse_port("  443 \r\n"),
        Ok(443),
        "expected surrounding whitespace to be trimmed before parsing"
    );
    assert!(
        parse_port("0").is_err(),
        "port 0 is reserved and should return Err"
    );
    assert!(
        parse_port("70000").is_err(),
        "70000 overflows u16 and should return Err"
    );
    assert!(
        parse_port("http").is_err(),
        "non-numeric text should return Err"
    );
}

#[test]
fn parses_host_port_and_propagates_errors() {
    assert_eq!(
        parse_host_port("localhost:3000"),
        Ok((String::from("localhost"), 3000)),
        "expected Ok((\"localhost\", 3000))"
    );
    assert!(
        parse_host_port("localhost").is_err(),
        "missing ':' should return Err"
    );
    assert!(
        parse_host_port(":3000").is_err(),
        "empty host before ':' should return Err"
    );
    assert!(
        parse_host_port("localhost:0").is_err(),
        "port 0 error from parse_port should propagate via `?`"
    );
}
