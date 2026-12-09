# Lesson 11: Ownership and Moves

> **What you'll learn:** Rust's three ownership rules, why assigning a `String` moves ownership instead of copying heap memory, how Rust prevents double frees at compile time, automatic cleanup when a scope ends, and moving values into and out of functions.
>
> **Before you start:** [Lesson 10: Stack and Heap](10-stack-and-heap.md).

In Lesson 10 you saw that a `String` has a 3-word header on the stack pointing
to bytes on the heap. That immediately raises a critical question: when should
that heap buffer be freed, and who is allowed to free it? Rust answers this at
compile time with **ownership** -- no garbage collector and no manual `free()`.

## The Three Ownership Rules

Every value in Rust follows three rules checked by the compiler:

1. Every value has a single **owner** (one variable).
2. There can only be **one owner at a time**.
3. When the owner goes out of scope, the value is automatically freed.

## Moves (and Preventing Double Frees)

If `let second = first;` simply copied `first`'s 3-word stack header, both
`first` and `second` would point at the same heap buffer. When both left scope,
Rust would try to free the same memory twice -- a **double free**. Instead,
Rust performs a **move**: ownership transfers to `second`, and `first` becomes
invalid:

```text
BEFORE `let second = first;`:
STACK                                  HEAP
+--------------------+                 +---+---+---+---+
| first: String      |                 | R | u | s | t |
|   ptr  ------------+---------------->|   |   |   |   |
|   len  = 4         |                 +---+---+---+---+
|   cap  = 4         |
+--------------------+

AFTER `let second = first;` (ownership MOVES from `first` to `second`):
STACK                                  HEAP (untouched -- zero bytes copied!)
+--------------------+                 +---+---+---+---+
| first: [moved]     |                 | R | u | s | t |
+--------------------+            +--->|   |   |   |   |
| second: String     |            |    +---+---+---+---+
|   ptr  ------------+------------+
|   len  = 4         |
|   cap  = 4         |
+--------------------+
```

Notice why moves are fast: only the 3-word stack header moves, while the heap
bytes stay right where they are. By contrast, small fixed-size stack types like
`i32` have no heap allocation, so `let y = x;` copies the 4 bytes and leaves
both `x` and `y` valid (Lesson 15 explains `Copy` in full).

## Moving Into and Out of Functions

Passing a `String` to a function by value moves ownership into that function's
parameter. Returning a `String` moves ownership back out to the caller:

```text
BEFORE calling `append_tag(msg, " [verified]")`:
  main() owns `msg` -----> HEAP ["Hello, Ada!"]

DURING `append_tag(mut text, tag)`:
  main()'s `msg` is moved (invalid)
  append_tag() owns `text` -----> HEAP ["Hello, Ada! [verified]"]

AFTER `append_tag` returns `text`:
  append_tag() frame popped
  main() owns `tagged` -----> HEAP ["Hello, Ada! [verified]"]
```

And if a function consumes a `String` without returning it (`consume_and_measure`),
its heap buffer is freed once automatically at the closing `}`:

```text
BEFORE `}` of `consume_and_measure`:
  text (OWNER) -----> HEAP ["Hello, Ada!"]

AFTER `}` of `consume_and_measure`:
  text popped from stack; heap buffer freed ONCE automatically.
```

Handing ownership in and returning `(String, usize)` back out works, but it is
tedious when you only want to inspect a value -- which is exactly why Lesson 12
introduces **borrowing**.

## When the compiler says no

Using a `String` after its ownership has moved to another variable fails to
compile:

```rust,noplayground
{{#include ../../lessons/11-ownership-and-moves/compile_fail/E0382-use-after-move.rs}}
```

The compiler rejects this with error code
[`E0382`](https://doc.rust-lang.org/error_codes/E0382.html):

```text
{{#include ../../lessons/11-ownership-and-moves/compile_fail/E0382-use-after-move.txt}}
```

Notice how clear `rustc`'s diagnostic is: it points to where `first` was
created, where it was moved (`let second = first;`), and where you tried to use
it afterward. Fix it by using `second` (the current owner), borrowing with `&`
(Lesson 12), or explicitly cloning when you truly need two separate heap
buffers (Lesson 15).

## Full Source

```rust,noplayground
{{#include ../../lessons/11-ownership-and-moves/src/main.rs}}
```

## Run It

```sh
cargo run -p l11-ownership-and-moves
```

You should see:

```text
Moved string now owned by second: Rust
Stack integers after let y = x: x = 10, y = 10
Inner scope owns: only alive in this inner block
Consumed greeting length: 11
After append_tag: Hello, Ada! [verified]
Returned ownership: 'Hello, Ada! [verified]' (22 bytes)
```

Run the lesson's tests with:

```sh
cargo test -p l11-ownership-and-moves
```

## Check Yourself

<!-- course:quiz 11-ownership-and-moves -->

## Try It Yourself

### Exercise 1: Take and Return Ownership

Implement two functions that move `String` ownership in and back out:
- `add_suffix(mut text: String, suffix: &str) -> String`: append `suffix`
  onto `text` and return ownership of `text`.
- `char_count_and_return(text: String) -> (String, usize)`: compute
  `text.chars().count()` and return `(text, count)` so the caller keeps
  ownership of the `String`.

<!-- course:exercise 11-ownership-and-moves/1-transfer-and-return -->

### Exercise 2: Chain Ownership Through a Pipeline

Implement `make_banner`: take ownership of a `String` named `raw`, trim
surrounding whitespace into a new owned `String` (`String::from(raw.trim())`),
and return a formatted banner `String` wrapped like `"=== <trimmed> ==="`.

<!-- course:exercise 11-ownership-and-moves/2-ownership-pipeline -->

### Exercise 3: Fix Use After Move (`E0382`)

This starter fails to compile with error `E0382` because `base` is moved
into `finish_label(base)` and then read again on the next line. Run
`cargo check -p x11-3-e0382-fix-use-after-move`, read the error, and fix
`make_excited_and_len` by reading `base.len()` BEFORE moving `base`.

<!-- course:exercise 11-ownership-and-moves/3-e0382-fix-use-after-move -->
