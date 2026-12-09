# Lesson 21: Enums and `match`

> **What you'll learn:** defining enums whose variants carry data, branching with exhaustive `match` expressions, using `_` as a wildcard pattern, attaching methods to enums, and understanding `E0004`.
>
> **Before you start:** [Lesson 19: Structs](19-structs.md) and [Lesson 20: Methods](20-methods.md).

A struct holds all of its fields at the same time. An **enum** holds **exactly
one** choice -- called a **variant** -- from a fixed list of possibilities.
(If you came from the C course, compare this with
[Lesson 23 of C From The Ground Up](https://cfromthegroundup.com/lessons/23-unions-and-enums):
in C you have to pair an `enum` tag with a `union` manually and remember to
check the tag before reading; in Rust, every enum is a safe tagged union whose
variants and data are checked by the compiler.)

## Enums With Data

Each variant inside a Rust `enum` can carry its own data in any of three shapes:

```rust,noplayground
#[derive(Debug)]
enum PlayerCommand {
    Load { title: String, seconds: u32 },
    Play,
    Pause,
    Volume(u8),
}
```

- **Unit-like** (`Play`, `Pause`): carries no extra data.
- **Tuple-like** (`Volume(u8)`): carries unnamed fields by position.
- **Struct-like** (`Load { title: String, seconds: u32 }`): carries named fields.

Just like structs, enums can have `impl` blocks with methods.

## Exhaustive `match` and the Wildcard `_`

`match` inspects a value and runs the first arm whose pattern fits. Because
`match` is an expression, every arm must produce the same type.

Crucially, `match` enforces **exhaustiveness**: the compiler verifies that
every single variant of the enum is covered. When several variants share the
same fallback, you can catch all remaining cases with the **wildcard pattern**
`_`:

```rust,noplayground
fn priority_badge(priority: &Priority) -> &str {
    match priority {
        Priority::High => "URGENT",
        _ => "normal",
    }
}
```

You can also combine patterns in a single arm with `|` (such as
`Self::Play | Self::Pause => "transport"`). Listing variants explicitly is
often safer than `_`, because adding a new variant later causes the compiler to
point out every `match` that needs updating.

## When the compiler says no

Leaving out even one variant of an enum in a `match` fails to compile:

```rust,noplayground
{{#include ../../lessons/21-enums-and-match/compile_fail/E0004-non-exhaustive-match.rs}}
```

The compiler rejects this with error code
[`E0004`](https://doc.rust-lang.org/error_codes/E0004.html):

```text
{{#include ../../lessons/21-enums-and-match/compile_fail/E0004-non-exhaustive-match.txt}}
```

Fix it by adding an explicit `Priority::High => "high"` arm (or a `_ => ...`
catch-all arm if a shared default is truly what you want).

## Full Source

```rust,noplayground
{{#include ../../lessons/21-enums-and-match/src/main.rs}}
```

## Run It

```sh
cargo run -p l21-enums-and-match
```

You should see:

```text
Priority High -> badge: URGENT (response: 1h)
Priority Medium -> badge: normal (response: 8h)
Priority Low -> badge: normal (response: 48h)
Load 'Rust Radio' (185s) | group: media
Play | group: transport
Set volume to 75% | group: media
Pause | group: transport
```

Run the lesson's tests with:

```sh
cargo test -p l21-enums-and-match
```

## Check Yourself

<!-- course:quiz 21-enums-and-match -->

## Try It Yourself

### Exercise 1: Areas of Shapes With an Enum

Using the `Shape` enum below, implement two methods inside `impl Shape`:
- `area(&self) -> f64`: return `std::f64::consts::PI * r * r` for
  `Circle(r)`, `width * height` for `Rectangle`, and `side * side` for
  `Square(side)`.
- `kind(&self) -> &str`: return `"circle"`, `"rectangle"`, or `"square"`.

<!-- course:exercise 21-enums-and-match/1-shape-area -->

### Exercise 2: Match Variants With Data in a Command Router

Using the `Command` enum below, implement `run_command(cmd: &Command) -> String`:
- `Command::Quit` returns `"bye"`.
- `Command::Echo(msg)` returns a clone of `msg`.
- `Command::Repeat { text, times }` returns `text` repeated `*times` times
  with no separator (e.g., `text = "ha"`, `times = 3` -> `"hahaha"`;
  `times = 0` -> `""`).

<!-- course:exercise 21-enums-and-match/2-command-router -->

### Exercise 3: Fix a Non-Exhaustive `match` (`E0004`)

This starter fails to compile with error `E0004` because `compass_code`
matches on `Direction` without handling `Direction::West`. Run
`cargo check -p x21-3-e0004-fix-exhaustive-match`, read the compiler error,
and add the missing `Direction::West => 'W'` arm.

<!-- course:exercise 21-enums-and-match/3-e0004-fix-exhaustive-match -->
