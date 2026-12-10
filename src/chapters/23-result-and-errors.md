# Lesson 23: `Result` and Errors

> **What you'll learn:** representing recoverable failures with `Result<T, E>`, propagating errors cleanly with `?`, returning `Result` from `main`, and knowing when to return an error versus when to panic.
>
> **Before you start:** [Lesson 6: Reading Input](06-reading-input.md) and [Lesson 22: `Option`](22-option.md).

`Option<T>` represents a value that might be absent, with no explanation of why.
When an operation can fail and the caller needs to know *what* went wrong, Rust
uses the standard library **`Result`** enum:

```rust,noplayground
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` wraps the success result (`T`), and `Err(reason)` wraps the error
(`E`). In Part 3 we use `String` for clear human-readable error messages; Lesson
40 teaches custom error enums and the `Error` trait.

## Propagating Errors With `?`

Matching on every fallible call quickly creates deeply nested boilerplate. The
**question mark operator** (`?`) performs **error propagation** in a single
character:

```rust,noplayground
let total_cents = parse_u32_field(total_str, "total")?;
let people = parse_u32_field(people_str, "people")?;
```

If the expression evaluates to `Ok(v)`, `?` produces `v` and continues. If it
evaluates to `Err(e)`, `?` immediately returns `Err(e)` from the enclosing
function. Because `?` returns early, it can only be used inside a function that
returns `Result` (or `Option`).

## `main` Returning `Result`

`main` itself can return `Result<(), String>`:

```rust,noplayground
fn main() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    run_session(&mut reader, &mut writer)?;
    Ok(())
}
```

When `main` returns `Ok(())`, the process exits with status `0`. When `main`
returns `Err(message)`, Rust prints `Error: "..."` to stderr and exits with a
non-zero status (`1`) -- without panicking.

## When to Return `Result` vs When to Panic

From this lesson onward, **no lesson panics on bad input or a missing file**:

- **Return `Result`** for recoverable conditions from the outside world: bad
  user input, unexpected EOF, zero divisors supplied by a user, missing files,
  or network errors.
- **Panic** (or call `.expect("why this invariant holds")`) only when a bug in
  the program breaks an internal invariant that should never happen.

## When the compiler says no

Using `?` inside a function whose return type is `()` (such as a default
`fn main()`) fails to compile because there is no `Result` or `Option` for `?`
to return early into:

```rust,noplayground
{{#include ../../lessons/23-result-and-errors/compile_fail/E0277-question-mark-in-unit-main.rs}}
```

The compiler rejects this with error code
[`E0277`](https://doc.rust-lang.org/error_codes/E0277.html):

```text
{{#include ../../lessons/23-result-and-errors/compile_fail/E0277-question-mark-in-unit-main.txt}}
```

Fix it by changing `fn main()` to `fn main() -> Result<(), String>` and ending
with `Ok(())` (or handle the `Result` directly with `match`).

## Full Source

```rust,noplayground
{{#include ../../lessons/23-result-and-errors/src/main.rs}}
```

## Run It

```sh
cargo run -p l23-result-and-errors
```

Type `1000 4` and press Enter. You should see:

```text
Enter bill total (cents) and people (e.g. 1000 4):
Each of 4 people pays 250 cents (remainder: 0 cents).
```

Try entering `1000 0`, `ten 4`, or pressing Ctrl+D (Ctrl+Z on Windows) for EOF:
the program reports the error cleanly on stderr and exits with status 1 instead
of panicking.

Run the lesson's tests with:

```sh
cargo test -p l23-result-and-errors
```

## Check Yourself

<!-- course:quiz 23-result-and-errors -->

## Try It Yourself

### Exercise 1: Parsing and Validating With `Result` and `?`

Implement two functions that never panic on bad input:
- `parse_port(text: &str) -> Result<u16, String>`: trim `text` and parse it
  as a `u16`. Return `Err` if parsing fails or if the port is `0`.
- `parse_host_port(spec: &str) -> Result<(String, u16), String>`: split
  `spec` on `':'` (`split_once(':')`), reject a missing `':'` or empty
  trimmed host with `Err`, and parse the port by calling `parse_port(...)?`.

<!-- course:exercise 23-result-and-errors/1-parse-and-validate -->

### Exercise 2: Chaining Steps With `?`

Implement two functions:
- `parse_pair(line: &str) -> Result<(i32, i32), String>`: split `line` on
  `','` (`split_once(',')`), trim each half, and parse both halves as `i32`
  (returning `Err` on missing comma or non-integer text).
- `divide_pair(line: &str) -> Result<i32, String>`: call `parse_pair(line)?`,
  return `Err` if the second integer is `0`, and return `Ok(a / b)`
  otherwise.

<!-- course:exercise 23-result-and-errors/2-propagate-with-question-mark -->

### Exercise 3: Validating Ranges and Falling Back Safely

Implement two functions:
- `parse_percentage(text: &str) -> Result<u8, String>`: trim `text`, parse
  it as `u8`, and return `Err` if parsing fails or if the value is greater
  than `100`.
- `percentage_or_default(text: &str, default: u8) -> u8`: call
  `parse_percentage(text)` and return `default` whenever it returns `Err`.

<!-- course:exercise 23-result-and-errors/3-recoverable-vs-fallback -->
