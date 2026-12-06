# Lesson 5: Control Flow

> **What you'll learn:** `if` / `else` as an expression, `loop` returning a value with `break`, `while` loops, `for` loops over exclusive and inclusive ranges, `continue`, and labelled breaks.
>
> **Before you start:** [Lessons 1-4](04-functions-and-expressions.md).

Programs become genuinely useful once they can make decisions and repeat work.
Because Rust is expression-oriented, even `if` and `loop` evaluate to values.
(If you came from the C course, compare this with
[Lesson 5](https://cfromthegroundup.com/lessons/05-conditional-statements) and
[Lesson 6](https://cfromthegroundup.com/lessons/06-loops) of C From The Ground
Up — notice there are no parentheses around conditions, no implicit integer-to-bool
conversions, and no `goto` needed to exit nested loops.)

## `if` as an Expression

An `if` tests a **condition** that must be a `bool`. Every **branch** (`if`,
`else if`, `else`) is a block expression, so you can return an `if` directly or
bind its result to a variable:

```rust,noplayground
fn classify_temperature(celsius: i32) -> &'static str {
    if celsius <= 0 {
        "freezing"
    } else if celsius < 20 {
        "cool"
    } else {
        "warm"
    }
}
```

When you use `if` as a value, every branch must evaluate to the exact same type
(otherwise the compiler reports `E0308`).

## `loop` Returning a Value

`loop` starts an infinite **loop** that stops only when `break` runs. Passing a
value to `break` hands that value out of the `loop` expression:

```rust,noplayground
let mut power = 1;
loop {
    if power >= target {
        break power;
    }
    power *= 2;
}
```

## `while` and `for` Over Ranges

- A `while` loop repeats its body while its `bool` condition stays `true`.
- A `for` loop steps cleanly over a **range**:
  - `1..10` is **exclusive** (`1` through `9`),
  - `1..=10` is **inclusive** (`1` through `10`).

Inside any loop, `continue` skips the remaining lines of the current pass and
jumps directly to the next iteration:

```rust,noplayground
for n in 1..=limit {
    if n % 2 != 0 {
        continue;
    }
    total += n;
}
```

## Labelled Breaks

A plain `break` exits only the innermost loop. Prefixing an outer loop with a
**loop label** (a single quote followed by a name, such as `'outer:`) lets
`break 'outer;` exit both loops at once:

```rust,noplayground
'outer: for row in 1..=10 {
    for col in 1..=10 {
        let product = row * col;
        if product >= limit {
            found = product;
            break 'outer;
        }
    }
}
```

## Full Source

```rust,noplayground
{{#include ../../lessons/05-control-flow/src/main.rs}}
```

## Run It

```sh
cargo run -p l05-control-flow
```

You should see:

```text
12 C feels cool
First power of two >= 50: 64
Halvings from 16 down to 1: 4
Sum of even numbers in 1..=10: 30
First grid product >= 35 (in 1..=10 x 1..=10): 36
```

Run the lesson's tests:

```sh
cargo test -p l05-control-flow
```

## Check Yourself

<!-- course:quiz 05-control-flow -->

## Try It Yourself

### Exercise 1: Ticket Price Tiers

Implement `ticket_price` using an `if` / `else if` / `else` expression:
ages strictly under `12` pay `8`, ages from `12` through `64` pay `15`, and
ages `65` and older pay `10`.

<!-- course:exercise 05-control-flow/1-ticket-price -->

### Exercise 2: Sum of Multiples

Use a `for` loop over the inclusive range `1..=limit` to return the sum of
every integer from `1` through `limit` that is divisible by `3` or `5`.
Make sure numbers divisible by both (like `15`) are counted only once.

<!-- course:exercise 05-control-flow/2-sum-of-multiples -->

### Exercise 3: Returning a Value from `loop`

Use a `loop` expression that returns via `break` the smallest positive
integer `n` (`u32`, starting at `1`) whose square `n * n` is strictly
greater than `target`.

<!-- course:exercise 05-control-flow/3-first-square-over -->
