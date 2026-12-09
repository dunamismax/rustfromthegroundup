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
    let mut iter = raw_args.iter().skip(1);
    let mut verbose = false;
    let mut limit: Option<usize> = None;
    let mut target: Option<String> = None;

    while let Some(&arg) = iter.next() {
        match arg {
            "-v" | "--verbose" => verbose = true,
            "--limit" => {
                let Some(&val) = iter.next() else {
                    return Err(String::from("--limit requires a positive integer value"));
                };
                let parsed: usize = val
                    .parse()
                    .map_err(|_| format!("invalid --limit value '{val}'"))?;
                if parsed == 0 {
                    return Err(String::from("--limit must be at least 1"));
                }
                limit = Some(parsed);
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag '{other}'"));
            }
            positional => {
                if target.is_some() {
                    return Err(format!("unexpected extra argument '{positional}'"));
                }
                target = Some(positional.to_string());
            }
        }
    }

    let Some(target) = target else {
        return Err(String::from("missing required target argument"));
    };

    Ok(ScanConfig {
        target,
        verbose,
        limit,
    })
}
