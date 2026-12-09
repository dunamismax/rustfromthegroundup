# Lesson 8: Tuples and Arrays

> **What you'll learn:** grouping mixed types into tuples, unpacking tuples with destructuring and dot-indexing, storing fixed-size collections of one type in arrays (`[T; N]` and `[val; N]`), zero-based `usize` indexing, runtime bounds checks that prevent silent out-of-bounds reads, and iterating with `for`.
>
> **Before you start:** [Lessons 1-7](07-strings.md).

Sometimes a single number or string is not enough: you want a pair of `(x, y)`
coordinates, a function that returns `(min, max, sum)` together, or a fixed
list of five test scores. Rust's two built-in fixed-size compound types --
**tuples** and **arrays** -- cover both cases cleanly. (If you came from the C
course, compare this with
[Lesson 8 of C From The Ground Up](https://cfromthegroundup.com/lessons/08-arrays):
in Rust, arrays know their own `.len()` and every `arr[i]` access is
bounds-checked at runtime so out-of-bounds reads panic instead of silently
corrupting memory.)

## Tuples and Destructuring

A **tuple** bundles a fixed number of values that can have *different* types:

```rust,noplayground
let record: (&str, u32, bool) = ("Ada", 95, true);
let (name, score, passed) = record;
println!("First tuple field via .0: {}", record.0);
```

You can unpack a tuple either by **destructuring** (`let (name, score, passed) = record;`)
or by dot-indexing from zero (`record.0`, `record.1`, `record.2`). An empty
tuple `()` is the unit type from Lesson 4.

## Arrays and Iterating with `for`

An **array** stores a fixed number of values that all share the *same* type.
Its type `[T; N]` bakes in both the element type `T` and the length `N`:

```rust,noplayground
let scores: [i32; 5] = [88, 72, 98, 91, 83];
let zeros: [i32; 4] = [0; 4]; // repeat syntax: 4 copies of 0
```

Prefer `for score in scores` when you want every element in order: it visits
every item cleanly without manual **index** math (`usize`, starting at `0`).
When you want one specific slot, use `table[0]` for the first element and
`table[table.len() - 1]` for the last.

## Bounds Checks and Out-of-Bounds Panics

Valid indices for an array of length `N` are `0` through `N - 1`. Accessing
`arr[N]` (or anything larger) trips Rust's **bounds check** and panics right
away:

```rust,noplayground
fn safe_lookup(values: [i32; 4], index: usize, fallback: i32) -> i32 {
    if index < values.len() {
        values[index]
    } else {
        fallback
    }
}
```

Checking `index < values.len()` guarantees the lookup can never panic. (Lesson
22 introduces `.get(index)`, which packages this check into an `Option`.)

## Full Source

```rust,noplayground
{{#include ../../lessons/08-tuples-and-arrays/src/main.rs}}
```

## Run It

```sh
cargo run -p l08-tuples-and-arrays
```

You should see:

```text
Record: Ada scored 95 (passed: true)
First tuple field via .0: Ada
Manhattan distance: 7
Scores summary -> min: 72, max: 98, sum: 432
Scores >= 90: 2
Zeros buffer: 4 elements, all equal to 0
First: 10, Last: 40
All table values: 10 20 30 40
Safe lookup at 2: 30
Safe lookup at 9: -1
```

Run the lesson's tests with:

```sh
cargo test -p l08-tuples-and-arrays
```

## Check Yourself

<!-- course:quiz 08-tuples-and-arrays -->

## Try It Yourself

### Exercise 1: Swap and Order a Tuple Pair

Implement two functions on `(i32, i32)` tuples:
- `swap_pair(pair: (i32, i32)) -> (i32, i32)`: destructure `pair` and
  return its two values in reverse order.
- `order_pair(pair: (i32, i32)) -> (i32, i32)`: return `(smaller, larger)`
  so the first element is always less than or equal to the second.

<!-- course:exercise 08-tuples-and-arrays/1-swap-and-order -->

### Exercise 2: Array Summary Tuple

Implement `array_stats`: given an array of four `i32` values, loop over the
array with `for` and return a 3-tuple `(min, max, sum)`.

<!-- course:exercise 08-tuples-and-arrays/2-array-stats -->

### Exercise 3: Bounds-Checked Array Lookup

Implement `bounded_lookup`: given a 5-element array `table`, an `index` of
type `usize`, and a `fallback` value, return `table[index]` when `index` is
inside the array bounds (`index < table.len()`) and `fallback` otherwise,
so the function never panics.

<!-- course:exercise 08-tuples-and-arrays/3-bounded-lookup -->
