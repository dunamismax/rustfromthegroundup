use x21_2_command_router::{Command, run_command};

#[test]
fn handles_quit_and_echo() {
    assert_eq!(
        run_command(&Command::Quit),
        "bye",
        "Command::Quit should return \"bye\""
    );
    let echo = Command::Echo(String::from("hello"));
    assert_eq!(
        run_command(&echo),
        "hello",
        "Command::Echo should return the message text"
    );
}

#[test]
fn handles_repeat_including_zero_times() {
    let three = Command::Repeat {
        text: String::from("ha"),
        times: 3,
    };
    assert_eq!(
        run_command(&three),
        "hahaha",
        "expected 'ha' repeated 3 times to be 'hahaha'"
    );

    let zero = Command::Repeat {
        text: String::from("ha"),
        times: 0,
    };
    assert_eq!(
        run_command(&zero),
        "",
        "expected repeating 0 times to return an empty string"
    );
}
