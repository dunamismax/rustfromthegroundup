# Glossary

Every new term introduced in UPPERCASE in a lesson is defined here, alongside
the lesson where it first appears.

## C

- **Cargo** ([Lesson 1](chapters/01-hello-world.md)): Rust's official build
  tool and package manager. Commands like `cargo run` and `cargo test` compile
  your code, run it, and check its tests.
- **Comment** ([Lesson 1](chapters/01-hello-world.md)): Notes written inside
  source code for human readers that the compiler ignores (`//` for a line
  comment, `//!` at the top of a file for module documentation).
- **Compiler** ([Lesson 1](chapters/01-hello-world.md)): The program (`rustc`
  in Rust) that reads your human-readable source code, checks it for errors,
  and translates it into machine code your computer can execute.
- **Constant** ([Lesson 2](chapters/02-variables-and-mutability.md)): A named
  compile-time value declared with `const` and an explicit type, never mutable,
  named in `SCREAMING_SNAKE_CASE`.
- **Crate** ([Lesson 1](chapters/01-hello-world.md)): A single unit of Rust
  code that the compiler compiles at once — either a binary crate (an
  executable program) or a library crate (reusable code used by other crates).

## F

- **Function** ([Lesson 1](chapters/01-hello-world.md)): A named, reusable
  block of code introduced with `fn`. Every runnable Rust program starts
  executing in its `main` function.

## I

- **Immutable** ([Lesson 2](chapters/02-variables-and-mutability.md)): Unable
  to be reassigned after creation. Every `let` variable in Rust is immutable by
  default unless marked `mut`.

## M

- **Macro** ([Lesson 1](chapters/01-hello-world.md)): A code-generating
  construct in Rust, recognized by the `!` at the end of its name (such as
  `println!`). Macros expand into ordinary Rust code during compilation.
- **Mutable** ([Lesson 2](chapters/02-variables-and-mutability.md)): Marked
  with `mut` so a variable's value may be changed in place.

## N

- **Newline** ([Lesson 1](chapters/01-hello-world.md)): The line-break
  character, written as `\n` inside a string literal, that moves subsequent text
  onto the next line.

## P

- **Package** ([Lesson 1](chapters/01-hello-world.md)): A directory containing
  a `Cargo.toml` manifest and one or more crates that Cargo knows how to build
  and test.

## R

- **rustup** ([Lesson 1](chapters/01-hello-world.md)): The official Rust
  toolchain installer and version manager. It installs `rustc`, `cargo`,
  `rustfmt`, and `clippy`, and switches versions automatically when a project
  has a `rust-toolchain.toml`.

## S

- **Scope** ([Lesson 2](chapters/02-variables-and-mutability.md)): The region
  inside curly braces (`{ ... }`) where a variable binding is alive and usable.
- **Shadowing** ([Lesson 2](chapters/02-variables-and-mutability.md)):
  Declaring a new variable with `let` using the same name as an earlier one,
  hiding the previous binding inside the current scope (even with a new type).
- **Statement** ([Lesson 1](chapters/01-hello-world.md)): An instruction that
  performs an action and usually ends with a semicolon (`;`).
- **String literal** ([Lesson 1](chapters/01-hello-world.md)): Fixed text
  written directly in source code inside double quotes, such as
  `"Hello, World!"`.

## T

- **Test** ([Lesson 1](chapters/01-hello-world.md)): A function marked with
  `#[test]` that `cargo test` runs automatically to verify that your program
  behaves as expected.

## V

- **Variable** ([Lesson 2](chapters/02-variables-and-mutability.md)): A name
  bound to a value with `let`.
