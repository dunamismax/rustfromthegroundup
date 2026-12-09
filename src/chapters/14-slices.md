# Lesson 14: Slices

> **What you'll learn:** borrowing a contiguous portion of a `String` or an array with string slices (`&str`) and array slices (`&[T]`, `&mut [T]`), slicing with range shortcuts, returning slices tied to their input, and why mutating a `String` while a slice of it is alive fails with `E0502`.
>
> **Before you start:** [Lesson 12: Borrowing](12-borrowing.md) and [Lesson 13: Mutable References](13-mutable-references.md).

A **slice** lets you borrow a contiguous piece of a `String` or an array
without copying a single byte. Under the hood, a slice is a two-word **fat
pointer** on the stack: a pointer (`ptr`) to the first element of the range and
a length (`len`).

## String Slices and Ranges

Slicing a `String` creates `&str` views directly into its existing heap buffer:

```text
BEFORE slicing `let sentence = String::from("Rust is fast");`:
STACK                                  HEAP
+----------------------+               +---+---+---+---+---+---+---+---+---+---+---+---+
| sentence: String     |               | R | u | s | t |   | i | s |   | f | a | s | t |
|   ptr  --------------+-------------->| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |10 |11 |
|   len = 12, cap = 12 |               +---+---+---+---+---+---+---+---+---+---+---+---+
+----------------------+

AFTER `let first = &sentence[..4]; let rest = &sentence[5..];`:
STACK                                  HEAP (zero bytes copied!)
+----------------------+               +---+---+---+---+---+---+---+---+---+---+---+---+
| sentence: String     |               | R | u | s | t |   | i | s |   | f | a | s | t |
|   ptr ---------------+-------------->| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |10 |11 |
|   len = 12, cap = 12 |                 ^                   ^
+----------------------+                 |                   |
| first: &str          |                 |                   |
|   ptr ---------------+-----------------+                   |
|   len = 4            |                                     |
+----------------------+                                     |
| rest: &str           |                                     |
|   ptr ---------------+-------------------------------------+
|   len = 7            |
+----------------------+
```

Four range shortcuts cover almost every slice you will ever write:

- `&s[start..end]` -- from `start` up to (not including) `end`
- `&s[..end]` -- from `0` up to `end`
- `&s[start..]` -- from `start` to `s.len()`
- `&s[..]` -- the whole string or array as a slice

Remember that string slice indices are **byte offsets** and must land on a
UTF-8 character boundary. Slicing in the middle of a multi-byte character
panics at runtime rather than producing corrupt UTF-8.

## Array Slices (`&[T]` and `&mut [T]`)

In Lesson 12, `sum_borrowed(values: &[i32; 5])` could only accept 5-element
arrays. Accepting a slice `&[i32]` lets one function handle arrays of *any*
length as well as sub-ranges such as `&scores[1..4]`:

```text
STACK
+---------------------------------+
| scores: [i32; 5]                |
|  [ 10 | 20 | 30 | 40 | 50 ]     |
|         ^                       |
|         |                       |
| window: &[i32]                  |
|   ptr --+   len = 3             |
+---------------------------------+
```

Mutable slices (`&mut [T]`) work the same way and let you modify just the
chosen sub-range in place (`zero_negatives(&mut readings[1..4])`).

## When the compiler says no

Because `first_word(&sentence)` returns a `&str` slice pointing directly into
`sentence`'s heap buffer, the borrow checker keeps `sentence` borrowed as
immutable until `word` finishes its last use. Calling `sentence.clear()` before
printing `word` fails to compile:

```rust,noplayground
{{#include ../../lessons/14-slices/compile_fail/E0502-mutate-while-sliced.rs}}
```

The compiler rejects this with error code
[`E0502`](https://doc.rust-lang.org/error_codes/E0502.html):

```text
{{#include ../../lessons/14-slices/compile_fail/E0502-mutate-while-sliced.txt}}
```

Fix it by finishing every use of `word` *before* calling `sentence.clear()`.

## Full Source

```rust,noplayground
{{#include ../../lessons/14-slices/src/main.rs}}
```

## Run It

```sh
cargo run -p l14-slices
```

You should see:

```text
String slices: first='Rust', rest='is fast'
Split by space: head='borrow', tail='checker rules'
Sum of 3-item array: 6, 5-item array: 150, middle window: 90
After zero_negatives on middle slice: [-5, 0, 12, 0, -9]
```

Run the lesson's tests with:

```sh
cargo test -p l14-slices
```

## Check Yourself

<!-- course:quiz 14-slices -->

## Try It Yourself

### Exercise 1: Return String Slices Without Allocating

Implement two functions that return `&str` slices into their input:
- `first_word(text: &str) -> &str`: return the slice before the first ASCII
  space (`' '`), or all of `text` if there is no space.
- `after_colon(line: &str) -> &str`: find the first `:` byte and return the
  trimmed slice after it (`trim()`); if there is no `:`, return `""`.

<!-- course:exercise 14-slices/1-string-slices -->

### Exercise 2: Sum and Clamp Array Slices

Implement two functions that work on slices of ANY length:
- `sum_slice(values: &[i32]) -> i32`: return the sum of all numbers in
  `values`, or `0` if `values` is empty.
- `clamp_slice(values: &mut [i32], low: i32, high: i32)`: update every
  element in `values` in place so values below `low` become `low` and
  values above `high` become `high`.

<!-- course:exercise 14-slices/2-array-slices -->

### Exercise 3: Fix Mutating a `String` While a Slice Is Alive (`E0502`)

This starter fails to compile with error `E0502` because `first` borrows a
slice of `line`, `line.clear()` tries to mutate `line`, and `first.len()`
still uses the slice afterward. Run
`cargo check -p x14-3-e0502-fix-sliced-mutation`, read the error, and
compute `first.len()` BEFORE calling `line.clear()` so the slice's borrow
ends first.

<!-- course:exercise 14-slices/3-e0502-fix-sliced-mutation -->
