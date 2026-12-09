# Lesson 32: Closures

> **What you'll learn:** inline closure syntax and type inference, how closures automatically capture variables by shared reference, mutable reference, or move, accepting closures with `Fn`, `FnMut`, and `FnOnce`, and returning closures with `move` and `impl Fn`.
>
> **Before you start:** [Lesson 13: Mutable References](13-mutable-references.md), [Lesson 29: Generics](29-generics.md), and [Lesson 30: Traits](30-traits.md).

Sometimes you want to pass a tiny piece of behavior into another function --
such as how to transform each number in a slice, or what to do for each item.
Regular function pointers (`fn(i32) -> i32`) work when the logic is completely
self-contained, but they cannot read local variables from the function that
created them. (If you came from the C course, compare this with
[Lesson 18 of C From The Ground Up](https://cfromthegroundup.com/lessons/18-function-pointers):
in C, callbacks need a separate `void *context` pointer to carry state; in Rust,
a **closure** bundles the code and its captured data safely in one zero-cost
value.)

## Closure Syntax and Type Inference

Write a closure inline using vertical bars around its parameters:

```rust,noplayground
let offset = 5;
let shifted = transform_all(&[10, 20, 30], |x| x + offset);
```

Unlike regular `fn` definitions, closures can usually omit parameter and return
type annotations: the compiler infers them from how the closure is used. Note
that once the compiler infers a closure's parameter type (for example `i32`),
that closure is locked to that single concrete type -- it is not generic.

## Three Capture Modes and `Fn` / `FnMut` / `FnOnce`

When a closure references a variable from its enclosing scope (a **capture**),
Rust automatically chooses the least restrictive capture mode the body needs:

| Capture mode | What the body does | Trait implemented | How many times callable? |
| --- | --- | --- | --- |
| Shared borrow (`&T`) | Only reads captured variables | `Fn` (and `FnMut`, `FnOnce`) | Many times, even concurrently |
| Mutable borrow (`&mut T`) | Mutates captured variables | `FnMut` (and `FnOnce`) | Many times (closure binding must be `mut`) |
| Move (`T`) | Consumes/moves a captured value | `FnOnce` | At most once |

Remember the trait hierarchy: every `Fn` is also `FnMut`, and every `FnMut` is
also `FnOnce`. Regular `fn` pointers also satisfy all three traits.

## Returning Closures With `move`

Put `move` before the parameter list to create a **move closure** that takes
ownership of every variable it captures:

```rust,noplayground
fn make_adder(delta: i32) -> impl Fn(i32) -> i32 {
    move |x| x + delta
}
```

Returning a closure from a function almost always requires `move`: the
function's local variables are dropped when it returns, so borrowing `delta`
would produce a dangling reference. Note that `move` controls **how values enter
the closure**, not whether the closure is `Fn` or `FnOnce` -- because `x +
delta` only reads `delta`, `make_adder` still returns `impl Fn(i32) -> i32` and
can be called as many times as you like.

## Full Source

```rust,noplayground
{{#include ../../lessons/32-closures/src/main.rs}}
```

## Run It

```sh
cargo run -p l32-closures
```

You should see:

```text
Concrete double twice: 20
Captured by &: [15, 25, 35] (offset still 5)
Captured by &mut: running total = 60
Captured by move (FnOnce): consumed 'draft' (len 5)
Returned move closure: 10 + 7 = 17, 25 + 7 = 32
```

Run the lesson's tests with:

```sh
cargo test -p l32-closures
```

## Check Yourself

<!-- course:quiz 32-closures -->

## Try It Yourself

### Exercise 1: Higher-Order Functions With `Fn`

Implement two functions that accept `Fn` closures:
- `map_i32<F: Fn(i32) -> i32>(values: &[i32], f: F) -> Vec<i32>`: apply `f`
  to every element of `values` and collect the results into a new `Vec<i32>`.
- `keep_if<F: Fn(i32) -> bool>(values: &[i32], predicate: F) -> Vec<i32>`:
  return a `Vec<i32>` containing only the elements for which `predicate(v)`
  returns `true`, preserving order.

<!-- course:exercise 32-closures/1-apply-and-filter -->

### Exercise 2: Mutating Closures With `FnMut`

Implement two functions that accept `FnMut` closures:
- `repeat_indexed<F: FnMut(usize)>(times: usize, mut action: F)`: invoke
  `action(i)` for each `i` from `0` up to `times` (exclusive).
- `count_matching<F: FnMut(i32) -> bool>(values: &[i32], mut predicate: F) -> usize`:
  return how many elements of `values` cause `predicate(v)` to return `true`.

<!-- course:exercise 32-closures/2-fnmut-accumulator -->

### Exercise 3: Returning `move` Closures

Implement two factory functions that return `impl Fn(...)` closures using
`move` so the returned closure owns its captured data:
- `make_multiplier(factor: i32) -> impl Fn(i32) -> i32`: return a closure
  that multiplies its input by `factor`.
- `make_greeter(prefix: String) -> impl Fn(&str) -> String`: return a
  closure that takes `name: &str` and returns `format!("{prefix}, {name}!")`.

<!-- course:exercise 32-closures/3-returning-move-closure -->
