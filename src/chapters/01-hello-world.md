# Lesson 1: Hello, World!

> **What you'll learn:** what `rustup`, Cargo, and the Rust compiler do, how `fn main()` starts a program, how `println!` writes text to the terminal, and how comments and tests work.
>
> **Before you start:** Nothing. Follow [Setting Up](../setup.md) to install Rust and clone the repository, and you are ready.

Welcome to Rust From The Ground Up! Every lesson in this course is a small,
runnable Rust program whose comments teach the lesson line by line. (If you
took the sister C course, you can compare this with
[Lesson 1 of C From The Ground Up](https://cfromthegroundup.com/lessons/01-hello-world) —
notice how Cargo handles building and running in one step with no `#include`
headers or manual compiler flags.)

## Three Tools: `rustup`, `rustc`, and `cargo`

When you work in Rust, three tools cooperate behind the scenes:

- **`rustup`** is the toolchain manager. It installs and updates Rust on your
  machine and automatically selects the version pinned in this repository's
  `rust-toolchain.toml`.
- **`rustc`** is the **compiler**. It reads your `.rs` source files, checks
  them for mistakes before the program ever runs, and turns valid code into
  machine code your computer can execute.
- **`cargo`** is Rust's build tool and package manager. Every lesson in this
  course is a Cargo **package** (a folder with a `Cargo.toml` file and source
  code) that compiles into a **crate**. When you run
  `cargo run -p l01-hello-world`, Cargo compiles the package with `rustc` and
  runs the resulting executable for you.

## Comments

Any text from `//` to the end of a line is a **comment**. The compiler ignores
comments completely; they exist for humans reading the code. Lines starting
with `//!` at the top of a file are documentation comments describing the whole
file.

## `fn main()` and Helper Functions

Every runnable Rust program starts executing at a **function** named `main`:

```rust,noplayground
fn main() {
    println!("{}", greeting());
    println!("{}", welcome_message());
}
```

- `fn` introduces a function.
- `main` is the required entry-point name.
- `()` means `main` takes no inputs.
- `{` and `}` enclose the function's body.

This lesson puts its text inside two tiny helper functions (`greeting` and
`welcome_message`) so that the automated **tests** at the bottom of the file
can check them directly:

```rust,noplayground
fn greeting() -> &'static str {
    "Hello, World!"
}
```

You do not need to understand `-> &'static str` yet — Lesson 4 explains
functions and return types properly, and Part 2 explains `&` and `'static`.
For now, read `-> &'static str` as "this function hands back a fixed piece of
text written in double quotes" (a **string literal**). Leaving off the
semicolon `;` on that last line returns the value.

Inside a string literal, `\n` is an escape sequence for a **newline**
character, breaking the output onto the next line:

```rust,noplayground
fn welcome_message() -> &'static str {
    "Welcome to Rust From The Ground Up!\nLet's write some Rust."
}
```

## `println!` Is a Macro

Inside `main`, we call `println!`:

```rust,noplayground
println!("{}", greeting());
```

The exclamation mark `!` tells you that `println!` is a **macro**, not an
ordinary function. A macro expands into Rust code while the compiler compiles
your program, which lets `println!` check format placeholders like `{}` at
compile time. `println!` prints the formatted text followed by a newline, and
the trailing `;` ends the **statement**.

## When the compiler says no

Rust's compiler errors are part of the lesson. One of the most common first-day
mistakes is forgetting the `!` on `println!`:

```rust,noplayground
{{#include ../../lessons/01-hello-world/compile_fail/E0423-missing-bang.rs}}
```

The compiler rejects this with error code
[`E0423`](https://doc.rust-lang.org/error_codes/E0423.html):

```text
{{#include ../../lessons/01-hello-world/compile_fail/E0423-missing-bang.txt}}
```

Notice how helpful that diagnostic is: `rustc` tells you it could not find a
*function* named `println`, points out that a *macro* named `println` exists,
and shows the exact fix: add `!` to write `println!("Hello, World!");`.

## Full Source

```rust,noplayground
{{#include ../../lessons/01-hello-world/src/main.rs}}
```

## Run It

From the root of the repository, run the lesson (the same command works on
Linux, macOS, and Windows):

```sh
cargo run -p l01-hello-world
```

You should see:

```text
Hello, World!
Welcome to Rust From The Ground Up!
Let's write some Rust.
```

You can also run the lesson's built-in tests:

```sh
cargo test -p l01-hello-world
```

## Check Yourself

<!-- course:quiz 01-hello-world -->

## Try It Yourself

Practise what this lesson taught using the self-checking exercises inside the
`exercises/` folder. Try each one yourself before opening its worked solution.

### Exercise 1: Custom Greeting

Replace `todo!()` inside `greeting` so that it returns `"Hello, Rust!"`.
Do not put a semicolon after the string literal.

<!-- course:exercise 01-hello-world/1-custom-greeting -->

### Exercise 2: Three-Line Banner

Replace `todo!()` inside `banner` so that it returns a single string
literal containing three lines separated by `\n`: `"Rust"`,
`"From The Ground"`, and `"Up"` (with no trailing `\n` at the end).

<!-- course:exercise 01-hello-world/2-three-line-banner -->

### Exercise 3: Fix the Missing `!` (`E0423`)

This starter does not compile because it triggers compiler error `E0423`.
Run `cargo check -p x01-3-e0423-fix-macro`, read the compiler's message,
and fix the line inside `announce` so the crate compiles cleanly.

<!-- course:exercise 01-hello-world/3-e0423-fix-macro -->
