# Lesson 6: Reading Input

> **What you'll learn:** reading lines from standard input with `read_line`, clearing the buffer in a loop, trimming Unix and Windows line endings with `trim`, parsing text into numbers with `parse::<T>()`, handling bad input with `match`, and stopping cleanly on EOF.
>
> **Before you start:** [Lessons 1-5](05-control-flow.md).

Up to now, every program worked only on hard-coded numbers. This lesson builds
the interactive input-handling pattern that later lessons in the course reuse
without re-explaining. (If you came from the C course, compare this with
[Lesson 3 of C From The Ground Up](https://cfromthegroundup.com/lessons/03-user-input):
in Rust, `read_line` grows its `String` buffer safely without fixed-size buffer
overflows.)

## Reading Lines from Standard Input

Programs read typed lines from **standard input** (`std::io::stdin()`) into a
growable `String` **buffer** (`String::new()`, taught in full in Lesson 7):

```rust,noplayground
let mut line = String::new();
line.clear();
match reader.read_line(&mut line) {
    Ok(0) => {
        let _ = writeln!(out, "\nEnd of input reached; exiting.");
        return;
    }
    Ok(_) => {}
    Err(_) => {
        let _ = writeln!(out, "\nCould not read input; exiting.");
        return;
    }
}
```

Three habits here prevent the most common beginner bugs:

1. **Always call `line.clear()` before `read_line` inside a loop.** `read_line`
   *appends* to `line`; without `clear()`, the previous line stays stuck at the
   front of the buffer!
2. **Always check for `Ok(0)` (EOF).** When a user closes input (`Ctrl+D` on
   Linux/macOS, `Ctrl+Z` then Enter on Windows) or pipes a short file into your
   program, `read_line` returns `Ok(0)` bytes read. If you ignore `Ok(0)`, an
   input loop spins forever.
3. **Accept `&mut impl BufRead` in helper functions.** `main` hands in
   `io::stdin().lock()`, while automated tests hand in plain strings via
   `"21\n".as_bytes()` — no keyboard needed.

## Trimming and Parsing with `match`

`read_line` keeps the trailing newline (`"\n"` on Linux/macOS, `"\r\n"` on
Windows). Calling `.trim()` removes surrounding spaces and both kinds of line
endings cleanly.

Next, **parsing** converts the trimmed text into a number using
`.parse::<i32>()`. The `::<i32>` part is nicknamed the **turbofish**: it tells
the compiler which type `.parse()` should build. Using **pattern matching**
(`match`) on `Ok(number)` vs. `Err(_)` handles non-numeric input gracefully
without crashing:

```rust,noplayground
match trimmed.parse::<i32>() {
    Ok(number) => {
        let doubled = number.saturating_mul(2);
        let _ = writeln!(out, "Double of {number} is {doubled}.");
        return;
    }
    Err(_) => {
        let _ = writeln!(
            out,
            "'{trimmed}' is not a whole number. Please try again."
        );
    }
}
```

## When the compiler says no

Because `.parse()` can convert text into many different types, calling it
without telling the compiler which type you want fails to compile:

```rust,noplayground
{{#include ../../lessons/06-reading-input/compile_fail/E0284-parse-needs-type.rs}}
```

The compiler rejects this with error code
[`E0284`](https://doc.rust-lang.org/error_codes/E0284.html):

```text
{{#include ../../lessons/06-reading-input/compile_fail/E0284-parse-needs-type.txt}}
```

Fix it by specifying the target type with turbofish (`.parse::<i32>()`) or by
writing a type annotation on the variable (`let parsed: Result<i32, _> = ...;`,
covered in Lesson 23).

## Full Source

```rust,noplayground
{{#include ../../lessons/06-reading-input/src/main.rs}}
```

## Run It

```sh
cargo run -p l06-reading-input
```

Try typing a word first, then an empty line, then a number:

```text
Enter a whole number: hello
'hello' is not a whole number. Please try again.
Enter a whole number: 
Please type a whole number (empty line ignored).
Enter a whole number: 21
Double of 21 is 42.
```

You can also press `Ctrl+D` (Linux/macOS) or `Ctrl+Z` followed by `Enter`
(Windows) at the prompt to see it exit cleanly on EOF, and run its automated
tests with:

```sh
cargo test -p l06-reading-input
```

## Check Yourself

<!-- course:quiz 06-reading-input -->

## Try It Yourself

### Exercise 1: Parse or Fall Back to a Default

Implement `parse_or_default`: trim whitespace from `text`, attempt to parse
it as an `i32`, and use `match` to return the parsed integer on `Ok(n)` or
`default` on `Err(_)`.

<!-- course:exercise 06-reading-input/1-parse-or-default -->

### Exercise 2: Sum Valid Numbers Until EOF

Implement `sum_valid_lines`: read lines from `reader` in a `loop` using
`read_line` until EOF (`Ok(0)`). Remember to `clear()` the buffer each
iteration, `trim()` each line, parse it as `i32`, add every valid integer
to a running total, and ignore blank or non-numeric lines.

<!-- course:exercise 06-reading-input/2-sum-valid-lines -->

### Exercise 3: Fix Ambiguous `.parse()` (`E0284`)

This starter fails to compile with error `E0284` because `rustc` cannot tell
which type `.parse()` should produce. Run
`cargo check -p x06-3-e0284-fix-parse`, read the error message, and add the
turbofish `::<i32>()` so `is_valid_integer` compiles cleanly.

<!-- course:exercise 06-reading-input/3-e0284-fix-parse -->
