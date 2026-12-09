# Lesson 22: `Option`

> **What you'll learn:** why Rust has no `null`, how `Option<T>` (`Some(T)` / `None`) encodes absence in the type system, handling options with `match`, `if let`, and `let ... else`, why bare `unwrap()` is dangerous, and using `map` and `unwrap_or` safely.
>
> **Before you start:** [Lesson 21: Enums and `match`](21-enums-and-match.md).

In many programming languages, almost any reference or pointer can silently be
`null`, and forgetting a single null check crashes your program at runtime.
Rust has **no `null`**. Instead, the standard library provides the **`Option`**
enum (automatically in scope everywhere):

```rust,noplayground
enum Option<T> {
    Some(T),
    None,
}
```

Here `<T>` is a placeholder for any type (such as `Option<u32>` or
`Option<&str>`; Lesson 29 covers generics in depth). Because `u32` and
`Option<u32>` are completely different types, the compiler guarantees a plain
`u32` is always present, and forces you to handle `None` before you can use the
value inside an `Option<u32>`.

## `match`, `if let`, and `let ... else`

You have three clean ways to unpack an `Option`:

- **`match`** when both `Some` and `None` need explicit expressions.
- **`if let`** when you only want to run code if the value matches one pattern:

  ```rust,noplayground
  if let Some(score) = alice_score {
      println!("if let found alice's score: {score}");
  }
  ```

- **`let ... else`** when you want to bind the inner value in the current scope
  and exit early (`return`, `break`, or `continue`) if the pattern does not
  match:

  ```rust,noplayground
  let Some(score) = find_score(records, name) else {
      return format!("Grade for {name}: no record found");
  };
  ```

## `unwrap()`, `expect()`, `map()`, and `unwrap_or()`

Calling `.unwrap()` on `Some(v)` returns `v`, but calling `.unwrap()` on `None`
**panics** and aborts the program. Never use bare `unwrap()` when `None` is a
normal case (such as a missing lookup or bad user input). When an invariant
genuinely guarantees `Some`, prefer `expect("why this cannot be None")`.

For everyday code, prefer methods that never panic:

- **`.map(func)`** applies `func` to the value inside `Some(v)` and returns
  `Some(func(v))`, leaving `None` as `None`.
- **`.unwrap_or(default)`** returns the inner value on `Some`, or `default` on
  `None`.

```rust,noplayground
find_score(records, name).map(add_five).unwrap_or(baseline)
```

## Full Source

```rust,noplayground
{{#include ../../lessons/22-option/src/main.rs}}
```

## Run It

```sh
cargo run -p l22-option
```

You should see:

```text
Lookup 'alice': Some(92)
Lookup 'zoe': None
10 / 2 = 5
10 / 0 = cannot divide by zero
if let found alice's score: 92
Grade for alice: 92/100
Grade for zoe: no record found
Bonus score (alice): 97
Bonus score (zoe): 50
```

Run the lesson's tests with:

```sh
cargo test -p l22-option
```

## Check Yourself

<!-- course:quiz 22-option -->

## Try It Yourself

### Exercise 1: Returning `Option` Instead of Panicking

Implement two functions:
- `find_first_even(numbers: &[i32]) -> Option<i32>`: return `Some(n)` for
  the first even number in `numbers`, or `None` if there are none.
- `safe_divide(numerator: i32, denominator: i32) -> Option<i32>`: return
  `None` when `denominator == 0`, otherwise `Some(numerator / denominator)`.

<!-- course:exercise 22-option/1-safe-lookup -->

### Exercise 2: `let ... else` and `if let`

Implement two functions:
- `format_email_domain(email: &str) -> String`: use `email.split_once('@')`
  with `let Some((user, domain)) = ... else { return String::from("invalid"); };`.
  Also return `"invalid"` if either `user` or `domain` is empty; otherwise
  return `format!("domain: {domain}")`.
- `greet_optional(name: Option<&str>) -> String`: use `if let` to return
  `format!("Hello, {n}!")` when `Some(n)` is given, or `"Hello, guest!"`
  when `None`.

<!-- course:exercise 22-option/2-let-else-and-if-let -->

### Exercise 3: Transforming Options With `map` and `unwrap_or`

Implement two panic-free functions using `Option::map` and `unwrap_or`:
- `label_bytes_or_zero(label: Option<&str>) -> usize`: return the byte
  length of the string inside `Some`, or `0` for `None`.
- `doubled_or_fallback(value: Option<i32>, fallback: i32) -> i32`: return
  double the integer inside `Some`, or `fallback` for `None`.

<!-- course:exercise 22-option/3-map-and-unwrap-or -->
