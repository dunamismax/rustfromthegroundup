//! # Exercise 2: Validate a `clap` Derive CLI
//!
//! Complete `parse_times(raw: &str) -> Result<u8, String>` (accepting `1..=10`
//! and returning a descriptive error otherwise) and
//! `format_greeting(args: &GreetArgs) -> String`:
//! - Base greeting is `"Hello, {name}!"` (or uppercased if `args.shout` is `true`).
//! - Repeat the greeting `args.times` times, joined by `"\n"`.

use clap::Parser;

pub fn parse_times(raw: &str) -> Result<u8, String> {
    let _ = raw;
    todo!()
}

/// Greet someone from the command line.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct GreetArgs {
    /// Person to greet.
    pub name: String,

    /// Number of times to repeat the greeting (1..=10).
    #[arg(short, long, default_value_t = 1, value_parser = parse_times)]
    pub times: u8,

    /// Shout the greeting in uppercase.
    #[arg(short, long)]
    pub shout: bool,
}

pub fn format_greeting(args: &GreetArgs) -> String {
    let _ = args;
    todo!()
}
