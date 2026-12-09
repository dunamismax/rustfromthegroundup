# Lesson 45: Parsing Text Formats

> **What you'll learn:** designing a hand-written, panic-free INI parser (`parse_ini`) with `thiserror`, reporting exact 1-based line and column diagnostics, decoding quoted escape sequences in a single UTF-8-safe pass, and testing every single error variant.
>
> **Before you start:** [Lesson 38: Expression Calculator](38-expression-calculator.md), [Lesson 40: Error Types](40-error-types.md), and [Lesson 42: Files and I/O](42-files-and-io.md).

`serde_json` handles JSON effortlessly, but real programs often read small
custom text formats -- configuration files, log lines, or lightweight INI
files. (If you came from the C course, compare this with
[Lesson 34 of C From The Ground Up](https://cfromthegroundup.com/lessons/34-parsing-data-files):
Rust's `&str` slices, `char_indices()`, and `thiserror` enums let us build a
parser that never overflows a buffer, never panics on invalid UTF-8 boundaries,
and points at the exact line and column of every syntax mistake.)

## The Grammar and Error Model

Our INI format supports:

- Blank lines and `#` or `;` full-line and inline comments.
- Section headers `[name]` (ASCII letters, digits, `_`, `-`, `.`).
- `key = value` pairs, with unquoted values or double-quoted values supporting
  **escape sequences** (`\"`, `\\`, `\n`, `\t`) so values can contain quotes,
  newlines, `#`, or `;`.
- Deterministic `BTreeMap<String, BTreeMap<String, String>>` output.

Every failure carries a 1-based **source span** (`Span { line, col }`) inside
`ParseError` (`#[derive(thiserror::Error)]`), covering all ten error modes:
unclosed sections, empty section names, trailing text after `]`, missing `=`,
empty keys, invalid identifiers, duplicate keys, unclosed quotes, unknown
escapes, and trailing characters after a closing quote.

## Ready for Fuzzing

Notice that `parse_ini(input: &str) -> Result<IniDoc, ParseError>` is a pure
function in `src/lib.rs` with zero I/O and zero unchecked slicing: every byte
index comes from `char_indices()` or `find(...)` on an ASCII delimiter. Later
in Part 8 (Lesson 63), you will hook `l45_parsing_text_formats::parse_ini`
directly into property-based tests (`proptest`) and `cargo-fuzz` to throw
millions of random inputs at it and confirm it never panics.

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/45-parsing-text-formats/src/lib.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/45-parsing-text-formats/src/main.rs}}
```

## Run It

Run the built-in sample INI demo:

```sh
cargo run -p l45-parsing-text-formats
```

You should see:

```text
[database]
  host = 127.0.0.1
  port = 5432
[server]
  greeting = Hello, "Rust"!
```

Try parsing both the valid and intentionally broken sample INI files:

```sh
cargo run -p l45-parsing-text-formats -- lessons/45-parsing-text-formats/samples/server.ini
cargo run -p l45-parsing-text-formats -- lessons/45-parsing-text-formats/samples/bad.ini
```

## Check Yourself

<!-- course:quiz 45-parsing-text-formats -->

## Try It Yourself

### Exercise 1: Parse an INI Section Header

Implement `parse_section_header(line: &str) -> Result<String, String>`:
- Trim leading and trailing whitespace from `line`.
- Require the line to begin with `'['` and contain a closing `']'`.
- Extract and trim the section name between `'['` and `']'`; reject empty
  names or names containing characters other than ASCII letters, digits,
  `'_'`, `'-'`, or `'.'`.
- Allow trailing whitespace or a `#`/`;` comment after `']'`, but reject
  any other trailing text.

<!-- course:exercise 45-parsing-text-formats/1-section-header -->

### Exercise 2: Parse a Quoted String with Escapes

Implement `parse_quoted(input: &str) -> Result<String, String>`:
- Require `input` to start with `'"'`.
- Scan left-to-right in a single pass, decoding `\"` -> `'"'`, `\\` -> `'\\'`,
  `\n` -> `'\n'`, and `\t` -> `'\t'`.
- Return an error on any other escape sequence (such as `\q`), on an
  unclosed quote, or on any non-whitespace characters after the closing `'"'`
  unless they begin with `'#'` or `';'`.

<!-- course:exercise 45-parsing-text-formats/2-quoted-value -->

### Exercise 3: UTF-8-Safe Line and Column Lookup

Implement `line_and_col(input: &str, byte_offset: usize) -> Option<(usize, usize)>`:
- Return `None` if `byte_offset > input.len()` or `!input.is_char_boundary(byte_offset)`.
- Otherwise compute the 1-based `(line, col)` at `byte_offset` in Unicode
  scalar values (`char`s), starting at `(1, 1)`.
- Every `'\n'` increments `line` by 1 and resets `col` to 1; ignore `'\r'`
  when advancing `col` so LF and CRLF inputs agree on column numbers.

<!-- course:exercise 45-parsing-text-formats/3-line-col-tracker -->
