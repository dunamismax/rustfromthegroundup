# Lesson 12: Borrowing

> **What you'll learn:** creating read-only references with `&`, passing borrows into functions so the caller keeps ownership, holding multiple shared references at the same time, why read-only text functions should accept `&str` instead of `&String`, and why mutating through a shared reference fails with `E0596`.
>
> **Before you start:** [Lesson 11: Ownership and Moves](11-ownership-and-moves.md).

In Lesson 11, inspecting a `String` without losing it meant passing it in and
returning `(String, usize)` back out. **Borrowing** solves that cleanly: a
**reference** (`&T`) lets another function read a value temporarily while the
caller keeps full ownership.

## Borrowing Instead of Moving

Putting `&` in front of a value creates a reference to it without transferring
ownership. Because the reference does not own the data, nothing is freed when
the reference leaves scope:

```text
BEFORE calling `byte_len(&title)`:
STACK (main frame)                     HEAP
+--------------------+                 +---+---+---+---+---+
| title: String      |                 | H | e | l | l | o |
|   ptr  ------------+---------------->|   |   |   |   |   |
|   len = 5, cap = 5 |                 +---+---+---+---+---+
+--------------------+

DURING `byte_len(text: &str)` (borrows without moving):
STACK                                  HEAP (untouched; still owned by `title`)
+--------------------+
| byte_len() frame   |
|   text: &str ------+-----------------+
+--------------------+                 v
| main() frame       |                 +---+---+---+---+---+
|   title: String    |                 | H | e | l | l | o |
|     ptr -----------+---------------->|   |   |   |   |   |
|     len=5, cap=5   |                 +---+---+---+---+---+
+--------------------+

AFTER `byte_len` returns:
STACK (main frame)                     HEAP (NOT freed! `title` still owns it)
+--------------------+                 +---+---+---+---+---+
| title: String      |                 | H | e | l | l | o |
|   ptr  ------------+---------------->|   |   |   |   |   |
|   len = 5, cap = 5 |                 +---+---+---+---+---+
+--------------------+
```

## Why `&str` Parameters Beat `&String`

When a function only needs to read text, prefer `text: &str` over `text: &String`:

```text
`&String` (two hops: reference -> String header -> heap bytes):
  r: &String ---> [ ptr | len | cap ] ---> [ H | e | l | l | o ]

`&str` (one direct view: ptr + len right at the bytes):
  s: &str [ ptr | len ] -----------------> [ H | e | l | l | o ]
```

Rust automatically converts `&String` into `&str` when you pass `&title` to a
`&str` parameter, *and* the exact same function also accepts string literals
such as `"borrow without moving"` with zero heap allocation.

## Many Simultaneous Shared Readers

Every `&T` is a **shared reference** (immutable by default). Because no shared
reference can modify the underlying value, you can create as many shared
references to the same owner at the same time as you like:

```text
STACK                                  HEAP
+--------------------+
| r1: &String -------+--+
| r2: &String -------+--+              +---+---+---+---+---+---+
| title: String <----+--+              | H | e | l | l | o | ! |
|   ptr  ------------+---------------->|   |   |   |   |   |   |
+--------------------+                 +---+---+---+---+---+---+
(Both `r1` and `r2` read safely at the same time.)
```

## When the compiler says no

Attempting to modify data through a shared reference (`&String`) fails to
compile:

```rust,noplayground
{{#include ../../lessons/12-borrowing/compile_fail/E0596-mutate-through-shared-ref.rs}}
```

The compiler rejects this with error code
[`E0596`](https://doc.rust-lang.org/error_codes/E0596.html):

```text
{{#include ../../lessons/12-borrowing/compile_fail/E0596-mutate-through-shared-ref.txt}}
```

Fix it either by returning a new `String` (such as `format!("{text}!")`) when
the function only needs to borrow, or by passing a mutable reference
(`&mut String`) when in-place mutation is intended -- which is the topic of
Lesson 13.

## Full Source

```rust,noplayground
{{#include ../../lessons/12-borrowing/src/main.rs}}
```

## Run It

```sh
cargo run -p l12-borrowing
```

You should see:

```text
Owner still holds 'Hello, Rust!' (12 bytes, 2 words)
Two shared readers see: 'Hello, Rust!' and 'Hello, Rust!'
Literal '&str' also works: 3 words
Sum of borrowed array: 150
Combined labels: Hello, Rust! / Part 2
```

Run the lesson's tests with:

```sh
cargo test -p l12-borrowing
```

## Check Yourself

<!-- course:quiz 12-borrowing -->

## Try It Yourself

### Exercise 1: Borrow Text Without Moving It

Implement two read-only functions that accept `&str` borrows:
- `count_words(text: &str) -> usize`: count how many whitespace-separated
  words appear in `text` (consecutive spaces or tabs count as one gap).
- `longer_byte_len(a: &str, b: &str) -> usize`: return the larger of
  `a.len()` and `b.len()`.

<!-- course:exercise 12-borrowing/1-borrow-to-inspect -->

### Exercise 2: Borrow Arrays and Strings Together

Implement two read-only borrowing functions:
- `count_above_borrowed(scores: &[i32; 5], threshold: i32) -> usize`:
  count how many elements in the borrowed array are `>= threshold`.
- `both_start_with(first: &str, second: &str, prefix: &str) -> bool`:
  return `true` only if BOTH borrowed strings start with `prefix`.

<!-- course:exercise 12-borrowing/2-borrow-array-and-labels -->

### Exercise 3: Fix Mutation Through Shared Reference (`E0596`)

This starter fails to compile with error `E0596` because `view` is an
immutable shared reference (`&String`), so calling `view.push_str("!")` is
forbidden. Run `cargo check -p x12-3-e0596-fix-shared-borrow`, read the
error, and fix `with_exclamation` to borrow `text: &str` and return a new
`String` built with `format!("{text}!")`.

<!-- course:exercise 12-borrowing/3-e0596-fix-shared-borrow -->
