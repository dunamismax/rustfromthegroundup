# Lesson 2: Variables and Mutability

> **What you'll learn:** how `let` binds variables, why variables are immutable by default, how `mut` allows updates, how shadowing works across scopes, and when to use `const`.
>
> **Before you start:** [Lesson 1: Hello, World!](01-hello-world.md).

In many programming languages, variables can be overwritten anywhere at any time.
Rust flips that default: every variable you bind with `let` is **immutable**
unless you explicitly opt in with `mut`. (If you came from the C course, you
can compare this with
[Lesson 2 of C From The Ground Up](https://cfromthegroundup.com/lessons/02-variables-and-data-types),
where C variables are mutable unless marked `const`.)

## Immutable by Default, Mutable with `mut`

A **variable** binds a name to a value using `let`:

```rust,noplayground
let round_one = 10;
let mut score = round_one;
score += 25;
```

- `round_one` has no `mut`, so the compiler guarantees nothing can reassign it
  later in the function.
- `score` uses `let mut`, telling both the compiler and future readers that
  this value is meant to change.
- `score += 25;` is shorthand for `score = score + 25;`.

Defaulting to immutability pays off quickly in real programs: when you hunt for
a bug, you can skip every binding without `mut` because the compiler already
proved it never changed.

## Shadowing and Scope

Sometimes you want to transform a value through a couple of steps and keep the
result immutable afterward. **Shadowing** lets you declare a brand-new variable
with the same name using `let`:

```rust,noplayground
let steps = 5;
let steps = steps + 3;

{
    let steps = steps * 2;
    println!("Inner scope steps: {steps}");
}
```

Every `{ ... }` block creates a **scope**. Inside the inner braces, the second
`let steps = steps * 2;` hides the outer `steps` (`8`) and holds `16`. As soon
as the closing `}` ends that scope, the inner binding disappears and the outer
`steps` (`8`) is back.

Shadowing also lets you change the *type* of a name (for example, binding
`"five"` and then shadowing it with `5`), whereas a `mut` variable can only
hold values of its original type.

## Compile-Time Constants (`const`)

A **constant** is declared with `const`:

```rust,noplayground
const STARTING_LIVES: i32 = 3;
const ROUND_BONUS: i32 = 50;
```

Three rules separate `const` from `let`:

1. A `const` must always state its type explicitly (here `: i32`, a whole
   number — Lesson 3 covers every numeric type).
2. A `const` can never be marked `mut`, and its value must be known at compile
   time.
3. By convention, constant names use `SCREAMING_SNAKE_CASE`.

## When the compiler says no

If you try to assign a new value to an immutable variable, the compiler stops
you before the program ever runs:

```rust,noplayground
{{#include ../../lessons/02-variables-and-mutability/compile_fail/E0384-assign-immutable.rs}}
```

The compiler rejects this with error code
[`E0384`](https://doc.rust-lang.org/error_codes/E0384.html):

```text
{{#include ../../lessons/02-variables-and-mutability/compile_fail/E0384-assign-immutable.txt}}
```

Notice the two-part diagnostic: `rustc` points at the first binding
(`let score = 10;`), points at the reassignment (`score = 20;`), and suggests
adding `mut` (`let mut score = 10;`) if mutating `score` is what you intended.

## Full Source

```rust,noplayground
{{#include ../../lessons/02-variables-and-mutability/src/main.rs}}
```

## Run It

```sh
cargo run -p l02-variables-and-mutability
```

You should see:

```text
Starting lives: 3
Score after two rounds: 35
Inner scope steps: 16
Outer scope steps: 8
Before shadowing, amount is text: five
After shadowing, amount is a number: 5
Total with bonus: 85
```

Run the lesson's tests:

```sh
cargo test -p l02-variables-and-mutability
```

## Check Yourself

<!-- course:quiz 02-variables-and-mutability -->

## Try It Yourself

### Exercise 1: Mutable Counter

Inside `final_count`, create a mutable variable starting at `0`, add `5`,
add `7`, subtract `2`, and return the final value (`10`).

<!-- course:exercise 02-variables-and-mutability/1-mutable-counter -->

### Exercise 2: Shadowing and Constants

Define a constant `BONUS: i32 = 100;`. Inside `total_points`, start with
`let total = 25;`, shadow `total` by adding `BONUS`, and return `total * 2`
(`250`) without using `mut`.

<!-- course:exercise 02-variables-and-mutability/2-shadow-and-const -->

### Exercise 3: Fix Immutable Reassignment (`E0384`)

This starter fails to compile with error `E0384` because `level` is
immutable. Run `cargo check -p x02-3-e0384-fix-mutability`, read the error
message, and fix `next_level` so it compiles cleanly and returns `2`.

<!-- course:exercise 02-variables-and-mutability/3-e0384-fix-mutability -->
