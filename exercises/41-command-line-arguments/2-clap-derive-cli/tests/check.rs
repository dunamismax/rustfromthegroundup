use clap::{CommandFactory, Parser};
use x41_2_clap_derive_cli::{GreetArgs, format_greeting};

#[test]
fn cli_passes_debug_assert_and_defaults() {
    GreetArgs::command().debug_assert();
    let args = GreetArgs::try_parse_from(["greet", "Ada"]).expect("default args");
    assert_eq!(args.name, "Ada");
    assert_eq!(args.times, 1);
    assert!(!args.shout);
    assert_eq!(format_greeting(&args), "Hello, Ada!");
}

#[test]
fn formats_repeated_shouting_greeting() {
    let args =
        GreetArgs::try_parse_from(["greet", "-t", "3", "--shout", "Grace"]).expect("valid flags");
    assert_eq!(
        format_greeting(&args),
        "HELLO, GRACE!\nHELLO, GRACE!\nHELLO, GRACE!"
    );
}

#[test]
fn rejects_out_of_range_times() {
    assert!(
        GreetArgs::try_parse_from(["greet", "--times", "0", "Ada"]).is_err(),
        "--times 0 must fail validation"
    );
    assert!(
        GreetArgs::try_parse_from(["greet", "--times", "11", "Ada"]).is_err(),
        "--times 11 must fail validation"
    );
}
