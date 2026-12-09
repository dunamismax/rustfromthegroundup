//! Binary entry point for Lesson 44: Build Your Own `grep`.
//!
//! Run it with: `cargo run -p l44-build-your-own-grep -- -r -i -n rust lessons/44-build-your-own-grep/samples`

use std::env;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

use clap::Parser;
use l44_build_your_own_grep::{Cli, run_search};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let stdout = io::stdout();
    let stderr = io::stderr();

    // Emit ANSI colors in `auto` mode ONLY when stdout is a real terminal
    // and the user has not opted out via the `NO_COLOR` environment variable.
    let no_color = env::var_os("NO_COLOR").is_some();
    let use_color = cli.color.should_color(stdout.is_terminal(), no_color);

    let mut out = stdout.lock();
    let mut err_out = stderr.lock();
    let outcome = run_search(&cli, use_color, &mut out, &mut err_out);
    ExitCode::from(outcome.exit_code())
}
