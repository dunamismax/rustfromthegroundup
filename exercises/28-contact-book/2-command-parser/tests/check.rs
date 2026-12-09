use x28_2_command_parser::{BookCommand, parse_book_command};

#[test]
fn parses_valid_commands_case_insensitively() {
    let add = parse_book_command("ADD Ada Lovelace | 555-0101").expect("valid add");
    assert!(
        matches!(add, BookCommand::Add { name, phone } if name == "Ada Lovelace" && phone == "555-0101"),
        "expected BookCommand::Add with trimmed name and phone"
    );

    let find = parse_book_command("  find Grace  ").expect("valid find");
    assert!(
        matches!(find, BookCommand::Find(name) if name == "Grace"),
        "expected BookCommand::Find(\"Grace\")"
    );

    let quit = parse_book_command("QUIT").expect("valid quit");
    assert!(
        matches!(quit, BookCommand::Quit),
        "expected BookCommand::Quit"
    );
}

#[test]
fn rejects_malformed_or_unknown_lines() {
    assert!(parse_book_command("").is_err(), "empty line should fail");
    assert!(
        parse_book_command("add no-pipe").is_err(),
        "add without '|' should fail"
    );
    assert!(
        parse_book_command("add | 555").is_err(),
        "add with empty name should fail"
    );
    assert!(
        parse_book_command("find   ").is_err(),
        "find without name should fail"
    );
    assert!(
        parse_book_command("rename Ada").is_err(),
        "unknown command should fail"
    );
}
