# Lesson 29: Generics

> **What you'll learn:** extracting reusable generic functions, structs, methods, and enums with type parameters, specializing methods for a single concrete type, and how monomorphization makes generics zero-cost at runtime.
>
> **Before you start:** [Lesson 19: Structs](19-structs.md), [Lesson 20: Methods](20-methods.md), [Lesson 22: `Option`](22-option.md), and [Lesson 23: `Result` and Errors](23-result-and-errors.md).

Up to now, every function and struct you wrote worked on one concrete type at a
time. If you needed a pair-swapping helper for `i32` and another for `String`,
you had to duplicate the exact same body twice. **Generics** let you write that
logic once and let the compiler specialize it for every type you use.

## Concrete Functions First, Then Generic Functions

Start from two concrete functions that do identical work:

```rust,noplayground
fn swap_i32(pair: (i32, i32)) -> (i32, i32) {
    (pair.1, pair.0)
}

fn swap_string(pair: (String, String)) -> (String, String) {
    (pair.1, pair.0)
}
```

Replace the concrete type with a **type parameter** `<T>` placed right after the
function name:

```rust,noplayground
fn swap_pair<T>(pair: (T, T)) -> (T, T) {
    (pair.1, pair.0)
}
```

When you call `swap_pair((10, 20))` or `swap_pair(("first", "second"))`, Rust
infers `T` automatically from the arguments. Notice that a single type
parameter `T` means both slots must share the same type; to accept two different
types, declare two parameters (`<A, B>`).

## Generic Structs, `impl<T>`, and Concrete Specializations

Structs can take type parameters too:

```rust,noplayground
#[derive(Debug)]
struct Tagged<T> {
    label: String,
    value: T,
}
```

- Write `impl<T> Tagged<T>` to add methods that work for **every** `T`.
- Write `impl Tagged<i32>` (without `<T>` after `impl`) to add methods like
  `is_positive(&self) -> bool` that exist **only** on `Tagged<i32>`.
- A struct can hold multiple type parameters (`struct Pair<A, B>`), and an
  individual method inside `impl<A, B> Pair<A, B>` can introduce its own extra
  type parameters (`fn mix<C, D>(self, other: Pair<C, D>) -> Pair<A, D>`).

## Generic Enums

You have already used two generic enums from the standard library: `Option<T>`
and `Result<T, E>`. Your own enums work the exact same way (`enum Slot<T> {
Filled(T), Empty }`). When constructing a variant that carries no value of type
`T` and the compiler has no other context to infer `T`, supply the concrete type
with turbofish syntax: `Slot::<i32>::Empty`.

## Monomorphization: Why Generics Are Zero-Cost

You might wonder whether generic code is slower than hand-written concrete
functions. In Rust it is not. At compile time, the compiler performs
**monomorphization**: it finds every concrete type you actually pass to
`swap_pair<T>` or `Tagged<T>` and emits a separate, specialized copy of the
machine code for each one (such as `swap_pair::<i32>` and `swap_pair::<&str>`).
There are no runtime type tags and no hidden heap allocations -- you get the
readability of one generic definition with the speed of hand-specialized code.

## Full Source

```rust,noplayground
{{#include ../../lessons/29-generics/src/main.rs}}
```

## Run It

```sh
cargo run -p l29-generics
```

You should see:

```text
Concrete swaps: (2, 1) and ("right", "left")
Generic swaps: (20, 10) and ("second", "first")
First items: Some(10) and Some("rust")
Concrete reading: temp = 22
Tagged count: steps = 4200 (positive: true)
Tagged note: city = Lisbon
Mixed pair: ("alpha", true)
Slots: filled=true -> Some(99), empty=false -> None
```

Run the lesson's tests with:

```sh
cargo test -p l29-generics
```

## Check Yourself

<!-- course:quiz 29-generics -->

## Try It Yourself

### Exercise 1: Generic Functions

Implement two generic functions:
- `last_item<T>(items: &[T]) -> Option<&T>`: return a reference to the last
  element of `items`, or `None` if the slice is empty.
- `swap_tuple<A, B>(pair: (A, B)) -> (B, A)`: return a tuple with the two
  elements swapped, working even when `A` and `B` are different types.

<!-- course:exercise 29-generics/1-generic-functions -->

### Exercise 2: A Generic `Holder<T>` Struct

Complete the generic struct `Holder<T>`:
- `Holder::new(value: T) -> Self`: store `value`.
- `get(&self) -> &T`: borrow the stored value.
- `set(&mut self, value: T)`: replace the stored value in place.
- `into_inner(self) -> T`: consume the holder and return its value.
- On `impl Holder<i32>` only: `doubled(&self) -> i32` returning `value * 2`.

<!-- course:exercise 29-generics/2-generic-holder -->

### Exercise 3: A Generic `Either<L, R>` Enum

Implement three methods on the generic enum `Either<L, R>`:
- `is_left(&self) -> bool`: return `true` for `Either::Left(_)`.
- `is_right(&self) -> bool`: return `true` for `Either::Right(_)`.
- `swap(self) -> Either<R, L>`: turn `Left(l)` into `Right(l)` and
  `Right(r)` into `Left(r)`.

<!-- course:exercise 29-generics/3-generic-either-enum -->
