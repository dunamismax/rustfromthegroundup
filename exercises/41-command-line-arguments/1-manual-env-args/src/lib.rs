//! # Exercise 1: Parse Raw Arguments by Hand
//!
//! Implement `parse_flag_args(raw_args: &[&str]) -> Result<ScanConfig, String>`:
//! - Skip `raw_args[0]` (the program name).
//! - Recognize `-v` or `--verbose` to set `verbose = true`.
//! - Recognize `--limit <usize>` (returning an error if the value is missing,
//!   not a valid `usize`, or `0`).
//! - Reject any other argument starting with `'-'` as an unknown flag.
//! - Require exactly one positional `target` argument (returning an error if
//!   missing or if more than one positional argument is supplied).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanConfig {
    pub target: String,
    pub verbose: bool,
    pub limit: Option<usize>,
}

pub fn parse_flag_args(raw_args: &[&str]) -> Result<ScanConfig, String> {
    let _ = raw_args;
    todo!()
}
