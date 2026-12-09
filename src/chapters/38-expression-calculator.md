# Lesson 38: Expression Calculator

> **What you'll learn:** combining everything from Part 4 -- generics, traits, iterators, borrowing structs with lifetimes, `Box<Expr>` recursive ASTs, and `Display` errors -- to build an interactive arithmetic expression calculator with precedence, parentheses, unary minus, and panic-free error reporting.
>
> **Before you start:** [Lesson 27: Modules and Visibility](27-modules-and-visibility.md), [Lesson 34: Iterator Adapters](34-iterator-adapters.md), [Lesson 35: Lifetimes in Depth](35-lifetimes-in-depth.md), [Lesson 36: Smart Pointers](36-smart-pointers.md), and [Lesson 37: Standard Traits](37-standard-traits.md).

This Part 4 project builds a real arithmetic expression calculator from scratch
using only the standard library. (If you came from the C course, compare this
with [Lesson 16 of C From The Ground Up](https://cfromthegroundup.com/lessons/16-simple-calculator):
where the C calculator handled a single `a op b` calculation, Rust's enums,
`Box<Expr>`, and traits make it clean to tokenize, parse arbitrarily nested
precedence trees, and report every syntax or math error without panicking.)

## The Three-Stage Pipeline

Just like a real compiler, the crate splits work into three clean modules:

1. **Lexer (`src/lexer.rs`):** scans input characters with
   `input.char_indices().peekable()` into a `Vec<Token>`, stripping whitespace
   and catching unknown characters or malformed numbers (`1.2.3`) with exact
   byte positions.
2. **Parser (`src/parser.rs`):** borrows `&'a [Token]` inside `Parser<'a>` and
   uses **recursive descent** to build a boxed **abstract syntax tree** (`Expr`)
   whose function call hierarchy encodes operator precedence directly:

```text
expr    := term (('+' | '-') term)*
term    := unary (('*' | '/') unary)*
unary   := '-' unary | primary
primary := NUMBER | '(' expr ')'
```

3. **Evaluator (`src/eval.rs`):** defines an `Eval` trait and implements it for
   `Expr`, catching division by zero cleanly via `Result<f64, CalcError>` and
   formatting every error variant with `std::fmt::Display`.

## Full Source

### `src/lib.rs`

```rust,noplayground
{{#include ../../lessons/38-expression-calculator/src/lib.rs}}
```

### `src/lexer.rs`

```rust,noplayground
{{#include ../../lessons/38-expression-calculator/src/lexer.rs}}
```

### `src/parser.rs`

```rust,noplayground
{{#include ../../lessons/38-expression-calculator/src/parser.rs}}
```

### `src/eval.rs`

```rust,noplayground
{{#include ../../lessons/38-expression-calculator/src/eval.rs}}
```

### `src/main.rs`

```rust,noplayground
{{#include ../../lessons/38-expression-calculator/src/main.rs}}
```

## Run It

```sh
cargo run -p l38-expression-calculator
```

Type expressions such as `2 + 3 * 4`, `(2 + 3) * 4`, `-(3 + 2) * 2`, `1 / 0`,
and `quit`. You should see:

```text
Expression Calculator (enter an expression, or 'quit' to exit)
2 + 3 * 4
= 14
(2 + 3) * 4
= 20
-(3 + 2) * 2
= -10
1 / 0
Error: division by zero
quit
Goodbye!
```

Run all unit and session tests with:

```sh
cargo test -p l38-expression-calculator
```

## Check Yourself

<!-- course:quiz 38-expression-calculator -->

## Try It Yourself

### Exercise 1: Build an Integer Tokenizer

Implement `lex_ints(input: &str) -> Result<Vec<Tok>, String>`:
- Skip ASCII/Unicode whitespace.
- Turn `+`, `-`, `*`, `/` into `Tok::Plus`, `Tok::Minus`, `Tok::Star`,
  `Tok::Slash`.
- Group consecutive ASCII digits (`'0'..='9'`) and parse them into
  `Tok::Num(i64)` (returning `Err(...)` if parsing overflows).
- Return `Err(format!("unexpected character '{ch}'"))` for any other
  character.

<!-- course:exercise 38-expression-calculator/1-simple-tokenizer -->

### Exercise 2: Evaluate a Boxed AST Through a Trait

Implement `Evaluate` for the recursive `Ast` enum:
- `Ast::Val(n)` returns `Ok(*n)`.
- `Ast::Neg(inner)` returns `Ok(-inner.evaluate()?)`.
- `Ast::Add(l, r)` and `Ast::Mul(l, r)` evaluate both children and add or
  multiply them.
- `Ast::Div(l, r)` returns `Err(String::from("division by zero"))` when the
  right side evaluates to `0`, otherwise performs integer division `lhs / rhs`.

<!-- course:exercise 38-expression-calculator/2-boxed-expr-eval -->

### Exercise 3: Evaluate `+` and `*` With Precedence

Implement `eval_add_mul(input: &str) -> Result<i64, String>` that evaluates
non-negative integer expressions containing `+` and `*` (with optional
whitespace), respecting that `*` binds tighter than `+`:
- `"2 + 3 * 4"` -> `Ok(14)`
- `"2 * 3 + 4"` -> `Ok(10)`
- Return `Err(...)` (never panic) on empty input, trailing operators, or
  invalid tokens.

<!-- course:exercise 38-expression-calculator/3-precedence-parser -->
