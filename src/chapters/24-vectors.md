# Lesson 24: Vectors

> **What you'll learn:** growable heap lists with `Vec<T>`, pushing and popping elements, indexing versus panic-free `.get()`, iterating by shared reference, mutable reference, and value, sorting in place, and why pushing while borrowed fails with `E0502`.
>
> **Before you start:** [Lesson 14: Slices](14-slices.md), [Lesson 22: `Option`](22-option.md), and [Lesson 23: `Result` and Errors](23-result-and-errors.md).

Fixed-size arrays (`[i32; 4]`) require knowing their length at compile time.
When a list needs to grow or shrink at runtime, Rust provides **`Vec<T>`** -- a
**vector** stored on the heap with a three-word `(ptr, len, capacity)` header on
the stack, just like `String`.

## Creating, Pushing, and Safe Lookups

Build a vector dynamically with `Vec::new()` and `.push(value)`, or from known
initial values with the `vec![...]` macro:

```rust,noplayground
let mut out = Vec::new();
for &value in raw {
    if value > 0 {
        out.push(value);
    }
}
```

When reading an element by position:

- `readings[i]` panics immediately if `i >= readings.len()`.
- `readings.get(i)` returns `Option<&T>`: `Some(&elem)` in bounds, or `None`
  out of bounds, with zero risk of panicking.

Prefer `&[T]` in function parameters that only read a vector, since `&Vec<T>`
automatically coerces to `&[T]` (and fixed-size arrays work too).

## Iterating and Sorting

A `for` loop chooses ownership based on how you pass the vector:

- `for x in &vec` borrows each element (`&T`); `vec` stays usable afterward.
- `for x in &mut vec` mutably borrows each element (`&mut T`), allowing in-place
  updates (`*x += offset`).
- `for x in vec` consumes `vec` by value (`T`), moving elements out without
  cloning (`vec` cannot be used after the loop).

Call `vec.sort()` to sort elements in ascending order in place, and `vec.pop()`
to remove and return the last element as `Option<T>`.

## When the compiler says no

Holding a reference to a vector element across a `.push()` fails to compile:

```rust,noplayground
{{#include ../../lessons/24-vectors/compile_fail/E0502-push-while-borrowed.rs}}
```

The compiler rejects this with error code
[`E0502`](https://doc.rust-lang.org/error_codes/E0502.html):

```text
{{#include ../../lessons/24-vectors/compile_fail/E0502-push-while-borrowed.txt}}
```

Why? Pushing an element can exceed `scores.capacity()`, forcing `Vec` to
allocate a new heap buffer, move all existing elements over, and free the old
buffer. If `first` (`&scores[0]`) stayed alive across `scores.push(40)`, it
would become a dangling pointer. Finish using `first` (or copy the `i32` value
out) before mutating the vector.

## Full Source

```rust,noplayground
{{#include ../../lessons/24-vectors/src/main.rs}}
```

## Run It

```sh
cargo run -p l24-vectors
```

You should see:

```text
Initial readings: [42, 18, 35, 29]
Index 1 via get: Some(18)
Index 9 via get: None
Sum by reference: 124 (len still 4)
After +5 and sort: [23, 34, 40, 47]
Popped highest: Some(47)
Consumed labels: alpha | beta | gamma
```

Run the lesson's tests with:

```sh
cargo test -p l24-vectors
```

## Check Yourself

<!-- course:quiz 24-vectors -->

## Try It Yourself

### Exercise 1: Building Vectors and Panic-Free Indexing

Implement two functions:
- `evens_up_to(limit: u32) -> Vec<u32>`: build and return a `Vec<u32>`
  containing every even number from `0` through `limit` (inclusive), in
  ascending order.
- `get_or_default(values: &[i32], index: usize, default: i32) -> i32`:
  return the element at `index` using `.get(index)`, or `default` if
  `index` is out of bounds (never panic).

<!-- course:exercise 24-vectors/1-safe-indexing-and-push -->

### Exercise 2: Mutating In Place and Sorting a Copy

Implement two functions:
- `scale_in_place(values: &mut [i32], factor: i32)`: multiply every element
  in `values` by `factor` in place.
- `sorted_copy(values: &[i32]) -> Vec<i32>`: build a new `Vec<i32>` with
  the same elements as `values`, sort it in ascending order, and return it
  without modifying the caller's slice.

<!-- course:exercise 24-vectors/2-mutate-and-sort -->

### Exercise 3: Fix Pushing to a `Vec` While Borrowed (`E0502`)

This starter fails to compile with error `E0502` because `first` holds a
shared reference into `items` across `items.push(extra)`. Run
`cargo check -p x24-3-e0502-fix-push-while-borrowed`, read the compiler
error, and copy the `i32` value (`let first = items[0];`) before calling
`items.push(extra)`.

<!-- course:exercise 24-vectors/3-e0502-fix-push-while-borrowed -->
