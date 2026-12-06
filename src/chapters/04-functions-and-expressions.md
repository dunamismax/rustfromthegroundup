# Lesson 4: Functions and Expressions

> **What you'll learn:** function parameters and return types, the difference between expressions and statements, `{ ... }` blocks as values, and the trailing semicolon trap.
>
> **Before you start:** [Lesson 1](01-hello-world.md), [Lesson 2](02-variables-and-mutability.md), and [Lesson 3](03-numbers-and-types.md).

In Lessons 1 through 3, you already saw small helper functions returning values.
Now let's examine how Rust functions really work, and why Rust's distinction
between **expressions** and **statements** shapes almost every line of Rust you
will write. (If you took the sister C course, compare this with
[Lesson 7 of C From The Ground Up](https://cfromthegroundup.com/lessons/07-functions).)

## Parameters, Arguments, and Return Types

A function declares its inputs as **parameters** inside `(...)`, and every
parameter must carry an explicit type annotation. Its **return type** follows
`->`:

```rust,noplayground
fn area(width: i32, height: i32) -> i32 {
    width * height
}
```

When you call `area(6, 4)`, the concrete values `6` and `4` are **arguments**.
The number and types of arguments must match the function signature exactly.

If a function only performs an action (such as printing) and does not hand back
a result, leave off `-> ...`. Behind the scenes, it returns the **unit type**
`()`, which represents "no meaningful value".

## Expressions vs. Statements, and Blocks as Values

Almost everything in Rust falls into one of two buckets:

- A **statement** performs an action and produces no value (for example,
  `let a = 10;`, or an expression followed by `;`).
- An **expression** evaluates to a value (such as `6 * 4`, `area(6, 4)`, or a
  **block** `{ ... }`).

Because a `{ ... }` block is an expression, you can bind the value of a whole
block directly to a variable:

```rust,noplayground
let subtotal = {
    let raw = item_cents * quantity;
    raw - 100
};
```

Inside the block, `raw` is a local helper that disappears at `}`. Because
`raw - 100` has **no trailing semicolon**, it becomes the value of the entire
block and binds to `subtotal`. Notice the semicolon *after* the closing `}`:
that ends the outer `let subtotal = ...;` statement.

## When the compiler says no

Two errors come up constantly when learning Rust functions.

### 1. The trailing semicolon trap (`E0308`)

Adding `;` to the final line of a function turns an expression into a statement
returning `()`:

```rust,noplayground
{{#include ../../lessons/04-functions-and-expressions/compile_fail/E0308-trailing-semicolon.rs}}
```

The compiler rejects this with error code
[`E0308`](https://doc.rust-lang.org/error_codes/E0308.html):

```text
{{#include ../../lessons/04-functions-and-expressions/compile_fail/E0308-trailing-semicolon.txt}}
```

The fix is right in the compiler's help line: remove the `;` so `n * 2` is
returned as an `i32`.

### 2. Wrong number of arguments (`E0061`)

Passing too few (or too many) arguments to a function is caught before the
program ever runs:

```rust,noplayground
{{#include ../../lessons/04-functions-and-expressions/compile_fail/E0061-wrong-arg-count.rs}}
```

The compiler rejects this with error code
[`E0061`](https://doc.rust-lang.org/error_codes/E0061.html):

```text
{{#include ../../lessons/04-functions-and-expressions/compile_fail/E0061-wrong-arg-count.txt}}
```

Pass both arguments (for example `add(5, 3)`) to fix it.

## Full Source

```rust,noplayground
{{#include ../../lessons/04-functions-and-expressions/src/main.rs}}
```

## Run It

```sh
cargo run -p l04-functions-and-expressions
```

You should see:

```text
6 x 4 room -> area: 24, perimeter: 20
Order total (with 150c shipping): 950c
Double then add one to 7: 15
```

Run the lesson's tests:

```sh
cargo test -p l04-functions-and-expressions
```

## Check Yourself

<!-- course:quiz 04-functions-and-expressions -->

## Try It Yourself

### Exercise 1: Rectangle Area and Perimeter

Implement `rectangle_area` to return `width * height` and
`rectangle_perimeter` to return `2 * (width + height)` as expression bodies
with no trailing semicolons.

<!-- course:exercise 04-functions-and-expressions/1-rectangle-math -->

### Exercise 2: Block Expression Checkout

Implement `checkout_total` by computing `subtotal` inside a `{ ... }` block
expression (`price_cents - discount_cents`), then returning
`subtotal + tax_cents`.

<!-- course:exercise 04-functions-and-expressions/2-block-expression -->

### Exercise 3: Fix the Trailing Semicolon Trap (`E0308`)

This starter fails to compile with error `E0308` because `triple` has a
stray semicolon on its final line. Run
`cargo check -p x04-3-e0308-trailing-semicolon`, read the compiler's help
message, and fix the function so it returns `n * 3`.

<!-- course:exercise 04-functions-and-expressions/3-e0308-trailing-semicolon -->
