# Lesson 41: Command-Line Arguments

> **What you'll learn:** reading raw process arguments with `std::env::args()`, why manual argument parsing gets fragile, and using `clap` with `features = ["derive"]` for typed positional arguments, short/long flags, `ValueEnum` choices, automatic `--help`, custom validation, and `try_parse_from` tests.
>
> **Before you start:** [Lesson 39: Testing](39-testing.md) and [Lesson 40: Error Types](40-error-types.md).

Command-line programs receive their arguments from the operating system before
`main` begins. (If you came from the C course, compare this with
[Lesson 15 of C From The Ground Up](https://cfromthegroundup.com/lessons/15-command-line-arguments):
where C hands you raw `int argc, char **argv` pointers to loop over by hand,
Rust gives you `std::env::args()` for simple cases and `clap` for full-featured
CLIs.)

## Raw Arguments with `std::env::args()`

`std::env::args()` returns an iterator of `String` values. Element `0` is always
the program's path or name; user-supplied arguments start at index `1`.

Two rules keep manual parsing safe and testable:

1. **Never index `args[1]` blindly.** If the user runs your program with no
   arguments, `args.len()` is `1` and `args[1]` panics. Use `.get(...)` or an
   iterator instead.
2. **Parse from a `&[&str]` slice helper.** Passing `&["prog", "hi", "3"]` into
   `parse_manual_args` lets unit tests cover missing values and bad integers
   without spawning child processes.

## Declarative CLIs with `clap` (`derive`)

As soon as a tool has optional flags (`-r` / `--repeat`), defaults, constrained
choices, and `--help` text, hand-written loops turn into boilerplate. `clap`
([docs.rs/clap](https://docs.rs/clap)) solves this declaratively.

In `Cargo.toml`, we enable `clap`'s optional **`derive` feature flag**:

```toml
clap = { version = "=4.6.10", features = ["derive"] }
```

Then we describe the CLI as an ordinary Rust struct and enum:

- `#[derive(Parser)]` turns every struct field into a **positional argument**
  or a **command-line flag** (`#[arg(short, long)]`).
- Ordinary `///` doc comments on the struct and fields become the `--help`
  output automatically.
- `#[derive(ValueEnum)]` restricts a flag (`--style plain|upper|lower`) to a
  closed set of choices.
- `#[arg(value_parser = parse_repeat_count)]` validates values as `clap` parses
  them, printing a clear error and exiting with non-zero **exit code** `2` on
  invalid input.
- In unit tests, `Cli::command().debug_assert()` verifies your `clap` attributes
  have no conflicting short flags, and `Cli::try_parse_from([...])` parses
  in-memory argument slices cleanly.

Note that when passing arguments through `cargo run`, put `--` between Cargo's
own flags and your program's flags:

```sh
cargo run -p l41-command-line-arguments -- --repeat 3 --style upper --numbered "hello rust"
```

## Full Source

```rust,noplayground
{{#include ../../lessons/41-command-line-arguments/src/main.rs}}
```

## Run It

```sh
cargo run -p l41-command-line-arguments -- --repeat 3 --style upper --numbered "hello rust"
```

You should see:

```text
1: HELLO RUST
2: HELLO RUST
3: HELLO RUST
```

Try asking for generated help or triggering validation:

```sh
cargo run -p l41-command-line-arguments -- --help
cargo run -p l41-command-line-arguments -- --repeat 0 "hello"
```

## Check Yourself

<!-- course:quiz 41-command-line-arguments -->

## Try It Yourself

### Exercise 1: Parse Raw Arguments by Hand

Implement `parse_flag_args(raw_args: &[&str]) -> Result<ScanConfig, String>`:
- Skip `raw_args[0]` (the program name).
- Recognize `-v` or `--verbose` to set `verbose = true`.
- Recognize `--limit <usize>` (returning an error if the value is missing,
  not a valid `usize`, or `0`).
- Reject any other argument starting with `'-'` as an unknown flag.
- Require exactly one positional `target` argument (returning an error if
  missing or if more than one positional argument is supplied).

<!-- course:exercise 41-command-line-arguments/1-manual-env-args -->

### Exercise 2: Validate a `clap` Derive CLI

Complete `parse_times(raw: &str) -> Result<u8, String>` (accepting `1..=10`
and returning a descriptive error otherwise) and
`format_greeting(args: &GreetArgs) -> String`:
- Base greeting is `"Hello, {name}!"` (or uppercased if `args.shout` is `true`).
- Repeat the greeting `args.times` times, joined by `"\n"`.

<!-- course:exercise 41-command-line-arguments/2-clap-derive-cli -->

### Exercise 3: Constrained Choices with `ValueEnum`

Implement `describe_report(args: &ReportArgs) -> String`:
- Format `"format=<fmt>, limit=<lim>"`, where `<fmt>` is `"text"`, `"csv"`,
  or `"json"` according to `args.format`, and `<lim>` is either the number
  in `args.limit` (e.g. `"50"`) or `"all"` when `args.limit` is `None`.

<!-- course:exercise 41-command-line-arguments/3-clap-value-enum -->
