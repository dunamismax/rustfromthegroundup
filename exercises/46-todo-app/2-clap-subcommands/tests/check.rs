use clap::{CommandFactory, Parser};
use x46_2_clap_subcommands::{TaskCli, summarize_command};

#[test]
fn parses_and_summarizes_all_subcommands() {
    TaskCli::command().debug_assert();

    let add = TaskCli::try_parse_from(["tasks", "add", "Review PR"]).expect("add");
    assert_eq!(summarize_command(&add), "add:Review PR");

    let done = TaskCli::try_parse_from(["tasks", "done", "7"]).expect("done");
    assert_eq!(summarize_command(&done), "done:7");

    let pending = TaskCli::try_parse_from(["tasks", "list"]).expect("list pending");
    assert_eq!(summarize_command(&pending), "list:pending");

    let all = TaskCli::try_parse_from(["tasks", "list", "--all"]).expect("list all");
    assert_eq!(summarize_command(&all), "list:all");
}
