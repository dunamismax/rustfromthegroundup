//! # Exercise 3: Constrained Choices with `ValueEnum`
//!
//! Implement `describe_report(args: &ReportArgs) -> String`:
//! - Format `"format=<fmt>, limit=<lim>"`, where `<fmt>` is `"text"`, `"csv"`,
//!   or `"json"` according to `args.format`, and `<lim>` is either the number
//!   in `args.limit` (e.g. `"50"`) or `"all"` when `args.limit` is `None`.

use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Text,
    Csv,
    Json,
}

#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct ReportArgs {
    /// Output format (`text`, `csv`, or `json`).
    #[arg(short, long, value_enum, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,

    /// Maximum number of rows to include.
    #[arg(short, long)]
    pub limit: Option<usize>,
}

pub fn describe_report(args: &ReportArgs) -> String {
    let fmt = match args.format {
        OutputFormat::Text => "text",
        OutputFormat::Csv => "csv",
        OutputFormat::Json => "json",
    };
    let lim = match args.limit {
        Some(n) => n.to_string(),
        None => String::from("all"),
    };
    format!("format={fmt}, limit={lim}")
}
