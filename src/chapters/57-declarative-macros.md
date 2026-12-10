# Lesson 57: Declarative Macros

> **What you'll learn:** writing `macro_rules!` declarative macros, fragment specifiers (`expr`, `ident`, `ty`, `literal`, `tt`), repetitions (`*`, `+`, optional trailing comma), macro hygiene and single evaluation, and deciding when a plain generic function is better than a macro.
>
> **Before you start:** [Lesson 21: Enums and `match`](21-enums-and-match.md) and [Lesson 29: Generics](29-generics.md).

You have invoked macros like `println!`, `vec!`, and `format!` since Lesson 1.
Now you learn how to build your own **declarative macros** using
`macro_rules!` -- Rust's built-in compile-time pattern matcher over syntax.

## Matchers, Fragment Specifiers, and Token Trees

Unlike C's `#define` preprocessor (which performs blind text replacement),
`macro_rules!` operates on parsed **token trees** and syntax nodes. Each arm
matches a syntax pattern on the left of `=>` and expands to ordinary Rust code
on the right, using **fragment specifiers** to describe what each metavariable
matches:

- `$e:expr` -- any Rust expression (automatically grouped so `2 + 3` never
  breaks operator precedence!).
- `$name:ident` -- an identifier (such as a struct or function name).
- `$t:ty` -- a type name (`i64`, `String`).
- `$lit:literal` -- a literal (`"m"`, `42`).
- `$tt:tt` -- a single token tree.

## Repetitions and Optional Trailing Commas

Repetitions let one macro handle any number of arguments:

- `$( $x:expr ),*` matches zero or more comma-separated expressions.
- `$( $x:expr ),+` matches one or more comma-separated expressions.
- `$(,)?` at the end accepts an optional trailing comma so multi-line calls
  stay tidy.

Inside the expansion, `$( ... )*` or `$( ... )+` repeats the generated code
once per captured item, as in `string_map!` and `sum_all!`.

## Macro Hygiene and Single Evaluation

Rust enforces **macro hygiene** for local variables: a `let temp = ...;`
created inside a macro expansion lives in its own syntax scope and cannot
accidentally shadow or overwrite a variable named `temp` in the caller's code.

Even with hygiene, be careful not to splice `$expr` twice in a macro body
(`$expr + $expr`) when `$expr` might have side effects. Bind `let temp = $expr;`
once first (as `double_once!` does) so the argument expression always evaluates
exactly once.

## When a Function Is Better

Macros are powerful, so it is tempting to overuse them. Default to a normal
function or generic function (`clamp_value<T: Ord>`) whenever possible:
functions have clear type-checked signatures, better error messages, single
argument evaluation, and seamless IDE navigation. Reach for `macro_rules!`
only when functions genuinely cannot do the job:

1. Variadic arguments (`sum_all!`, `string_map!`, `vec!`).
2. Custom DSL syntax (`key => val`).
3. Generating distinct named items or boilerplate trait `impl`s
   (`define_unit!`).

## Full Source

```rust,noplayground
{{#include ../../lessons/57-declarative-macros/src/main.rs}}
```

## Run It

```sh
cargo run -p l57-declarative-macros
```

You should see:

```text
string_map! entries: host=localhost, port=8080
sum_all!(2, 4, 6, 8) = 20
Generated newtypes: 120 m, 15 s (avg 8 m/s)
Hygiene preserved: caller temp = 100, macro doubled = 14
Function vs macro: clamp_value(15, 0, 10) = 10
```

Run the lesson's tests with:

```sh
cargo test -p l57-declarative-macros
```

## Check Yourself

<!-- course:quiz 57-declarative-macros -->

## Try It Yourself

### Exercise 1: A `string_set!` Literal Macro

Implement `#[macro_export] macro_rules! string_set` so `string_set![]`
returns an empty `std::collections::HashSet<String>` and
`string_set!["a", "b",]` (with an optional trailing comma) inserts each
item converted with `String::from(...)` and returns the populated set. Use
the full path `::std::collections::HashSet` inside the macro expansion so
callers do not need to import `HashSet`.

<!-- course:exercise 57-declarative-macros/1-string-set-macro -->

### Exercise 2: Counting Macro Arguments Without Evaluating Them

Implement `#[macro_export] macro_rules! count_exprs` so it returns the
number of comma-separated expressions passed to it (`usize`), supporting
zero or more arguments and an optional trailing comma, without evaluating
any of the argument expressions at runtime.

<!-- course:exercise 57-declarative-macros/2-count-items-macro -->

### Exercise 3: Generating Strongly Typed IDs with a Macro

Implement `#[macro_export] macro_rules! define_id` taking
`($name:ident, $inner:ty)` so it expands to a `pub struct $name($inner);`
deriving `Debug, Clone, Copy, PartialEq, Eq`, plus an `impl $name` block
with `pub fn new(raw: $inner) -> Self` and `pub fn raw(self) -> $inner`.

<!-- course:exercise 57-declarative-macros/3-newtype-macro -->
