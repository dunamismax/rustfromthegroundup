# Lesson 26: Patterns in Depth

> **What you'll learn:** destructuring structs and enums in `let` and `match`, nested patterns, match guards (`if`), `@` bindings, ignoring fields with `..`, and the `matches!` macro.
>
> **Before you start:** [Lesson 19: Structs](19-structs.md), [Lesson 21: Enums and `match`](21-enums-and-match.md), and [Lesson 22: `Option`](22-option.md).

You have already used simple patterns with `match`, `if let`, and `let ... else`.
Rust's pattern syntax goes much further: you can unpack deeply nested data
structures, constrain values with ranges and conditions, and bind values while
testing them -- all inside one `match` arm.

## Destructuring Structs and Nested Patterns

You can unpack a struct's fields directly in a `let` statement:

```rust,noplayground
let Endpoint { host, port } = &api;
```

Inside `match`, patterns compose to any depth. A **nested pattern** lets you
unpack an enum variant and a struct stored inside it at the same time, matching
literal field values like `port: 443` and ignoring unneeded fields with `..`:

```rust,noplayground
Payload::Transfer {
    from: Endpoint { host, port: 443 },
    bytes,
}
```

## `@` Bindings and Match Guards

- An **`@` binding** (`code @ 200..=299`) checks that a value matches a pattern
  or range *and* binds that value to a variable name at the same time:

  ```rust,noplayground
  Payload::StatusCode(code @ 200..=299) => format!("Status {code} -> success ({code})"),
  ```

- A **match guard** (`pattern if condition`) attaches an extra boolean test to
  an arm:

  ```rust,noplayground
  Payload::Transfer {
      from: Endpoint { host, port: 443 },
      bytes,
  } if *bytes >= 1_000_000 => ...
  ```

  Because the compiler does not evaluate arbitrary `if` guards when checking
  exhaustiveness, always keep a non-guarded fallback arm below guarded arms.

## The `matches!` Macro

Whenever a `match` only returns `true` or `false`, replace it with the standard
library's `matches!(value, pattern)` macro, which supports `|`, ranges, nested
patterns, `..`, and `if` guards:

```rust,noplayground
fn is_ok_or_ping(payload: &Payload) -> bool {
    matches!(payload, Payload::Ping | Payload::StatusCode(200..=299))
}
```

## Full Source

```rust,noplayground
{{#include ../../lessons/26-patterns-in-depth/src/main.rs}}
```

## Run It

```sh
cargo run -p l26-patterns-in-depth
```

You should see:

```text
Destructured host=api.example.com, port=443
Ping -> heartbeat | ok_or_ping=true | secure_transfer=false
Status 201 -> success (201) | ok_or_ping=true | secure_transfer=false
Status 404 -> client error (404) | ok_or_ping=false | secure_transfer=false
Status 503 -> server error (503) | ok_or_ping=false | secure_transfer=false
Secure large transfer from api.example.com: 2048000 bytes | ok_or_ping=false | secure_transfer=true
Transfer from local.dev:8080: 512 bytes | ok_or_ping=false | secure_transfer=false
```

Run the lesson's tests with:

```sh
cargo test -p l26-patterns-in-depth
```

## Check Yourself

<!-- course:quiz 26-patterns-in-depth -->

## Try It Yourself

### Exercise 1: Destructuring Structs and Nested Enums

Using `Coords` and `Pin` below, implement `describe_pin(pin: &Pin) -> String`:
- `Pin::Home(Coords { x: 0, y: 0 })` returns `"home at origin"`.
- Any other `Pin::Home(Coords { x, y })` returns `format!("home at ({x}, {y})")`.
- `Pin::Work { label, at: Coords { x, y } }` returns
  `format!("work '{label}' at ({x}, {y})")`.

<!-- course:exercise 26-patterns-in-depth/1-destructure-and-nest -->

### Exercise 2: Match Guards and `@` Bindings

Implement two functions:
- `classify_status(code: u16) -> String`: use `@` bindings with ranges to
  return `format!("ok ({c})")` for `200..=299`, `format!("client ({c})")`
  for `400..=499`, `format!("server ({c})")` for `500..=599`, and
  `format!("other ({other})")` for any other code.
- `evaluate_reading(reading: Option<i32>, limit: i32) -> String`:
  use match guards to return `"above limit"` if `Some(v)` with `v > limit`,
  `"negative"` if `Some(v)` with `v < 0`, `"within range"` for any other
  `Some(_)`, and `"no reading"` for `None`.

<!-- course:exercise 26-patterns-in-depth/2-guards-and-at-bindings -->

### Exercise 3: Checking Patterns With `matches!`

Using the `Token` enum below, implement two functions with `matches!`:
- `is_punctuation(token: &Token) -> bool`: return `true` for `Token::Comma`
  or `Token::Semicolon`, and `false` otherwise.
- `is_positive_number(token: &Token) -> bool`: return `true` only when
  `token` is `Token::Number(n)` with `*n > 0`.

<!-- course:exercise 26-patterns-in-depth/3-matches-macro -->
