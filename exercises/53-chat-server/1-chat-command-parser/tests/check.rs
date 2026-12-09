use x53_1_chat_command_parser::{Command, parse_line, validate_nick};

#[test]
fn parses_all_commands_and_blank_lines() {
    assert_eq!(
        parse_line("   \r\n"),
        None,
        "blank lines should return None"
    );
    assert_eq!(
        parse_line("/nick   grace_h  \r\n"),
        Some(Command::Nick("grace_h".to_string()))
    );
    assert_eq!(parse_line("/who\n"), Some(Command::Who));
    assert_eq!(parse_line("/quit\r\n"), Some(Command::Quit));
    assert_eq!(
        parse_line("hello world!\r\n"),
        Some(Command::Say("hello world!".to_string()))
    );
}

#[test]
fn validates_nicknames_strictly() {
    assert_eq!(validate_nick("ada-99"), Ok("ada-99".to_string()));
    assert!(validate_nick("").is_err(), "empty nick must be rejected");
    assert!(
        validate_nick("   ").is_err(),
        "whitespace-only nick must be rejected"
    );
    assert!(
        validate_nick("two words").is_err(),
        "spaces inside nick must be rejected"
    );
    assert!(
        validate_nick(&"x".repeat(21)).is_err(),
        "nicks longer than 20 chars must be rejected"
    );
}
