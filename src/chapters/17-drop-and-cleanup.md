# Lesson 17: Drop and Cleanup

> **What you'll learn:** how Rust cleans up values automatically at the end of scope (`Drop` and RAII), reverse-declaration (LIFO) drop order, releasing a value early with `drop(value)`, why Rust has no manual `free`, and why moving out of a shared reference fails with `E0507`.
>
> **Before you start:** [Lesson 11: Ownership and Moves](11-ownership-and-moves.md), [Lesson 12: Borrowing](12-borrowing.md), and [Lesson 15: Copy and Clone](15-copy-and-clone.md).

Rule 3 of ownership says that when an owner leaves scope, Rust frees its value
automatically. That deterministic cleanup step is called **Drop**, and tying
resource cleanup to scope is known as **RAII** (*Resource Acquisition Is
Initialization*). (If you came from the C course, compare this with
[Lesson 13 of C From The Ground Up](https://cfromthegroundup.com/lessons/13-dynamic-memory-allocation):
in C, forgetting `free()` leaks memory and calling `free()` twice corrupts the
heap; in Rust, the compiler inserts `Drop` at the exact end of each owner's
scope, so there is no manual `free()`.)

## Reverse Drop Order (LIFO)

Local variables in the same block are dropped in **reverse order of
declaration** -- last created, first dropped -- matching how stack frames pop:

```text
BEFORE closing `}` of the inner block:
STACK (top -> bottom)                 HEAP
+----------------------+              +---+---+---+---+---+---+
| second: Tracked      |              | s | e | c | o | n | d |
|   ptr  --------------+------------->+---+---+---+---+---+---+
+----------------------+              +---+---+---+---+---+
| first: Tracked       |              | f | i | r | s | t |
|   ptr  --------------+------------->+---+---+---+---+---+
+----------------------+

AT closing `}` (popped and dropped top-to-bottom):
  Step 1: `second`'s Drop runs -> prints "dropping: second", frees "second"
  Step 2: `first`'s Drop runs  -> prints "dropping: first",  frees "first"
```

## Releasing Early With `drop(value)`

Rust forbids calling `value.drop()` directly, because the compiler would still
run `Drop` again at the closing `}` and trigger a double free. Whenever you
want to release a value before its scope ends, call the standard library
function `drop(value)`:

```rust,noplayground
pub fn drop<T>(_x: T) {}
```

There is no magic in `drop(value)`: it simply takes ownership by move, and its
empty `{}` body immediately ends, freeing the value right there and making the
old variable unusable (`E0382`). Likewise, moving a value into another function
transfers drop responsibility to that function's parameter.

## When the compiler says no

Trying to move a `String` out from behind a shared reference (`&String` or
`&(String, i32)`) fails to compile:

```rust,noplayground
{{#include ../../lessons/17-drop-and-cleanup/compile_fail/E0507-move-out-of-ref.rs}}
```

The compiler rejects this with error code
[`E0507`](https://doc.rust-lang.org/error_codes/E0507.html):

```text
{{#include ../../lessons/17-drop-and-cleanup/compile_fail/E0507-move-out-of-ref.txt}}
```

Why? Because the caller still owns the `String` and will drop it when its scope
ends:

```text
FORBIDDEN (error E0507):
  caller's `original` STILL owns heap buffer --+--> [ "Rust" ]
  stolen `*r` would ALSO own that buffer ------+      ^
  When both owners leave scope -> DOUBLE FREE!
```

Fix it by cloning explicitly (`text.clone()` or `entry.0.clone()`) when you
need an independent owned `String`, or by taking ownership by value when the
caller no longer needs it.

## Full Source

```rust,noplayground
{{#include ../../lessons/17-drop-and-cleanup/src/main.rs}}
```

## Run It

```sh
cargo run -p l17-drop-and-cleanup
```

You should see:

```text
1. Reverse drop order inside a scope:
  alive: first and second
  dropping: second
  dropping: first
2. Early cleanup with drop(value):
  created: long-lived and temp-lock
  dropping: temp-lock
  still running after temp-lock was dropped
  still alive: long-lived
  dropping: long-lived
3. Moving transfers drop responsibility:
  inside consume_tracked: moved-item
  dropping: moved-item
  back in main after consume_tracked (10 bytes)
4. Cloned safely from shared ref: 'resource' -> 'resource [copied]'
```

Run the lesson's tests with:

```sh
cargo test -p l17-drop-and-cleanup
```

## Check Yourself

<!-- course:quiz 17-drop-and-cleanup -->

## Try It Yourself

### Exercise 1: Scope Ownership and Early `drop`

Implement two functions:
- `consume_and_measure(text: String) -> usize`: take ownership of `text`,
  compute its byte length, and let it drop when the function returns.
- `release_then_build(temp_label: &str, final_label: &str) -> String`:
  create an owned `String` from `temp_label`, save its byte length,
  release it early with `drop(...)`, and return
  `format!("{final_label} (replaced {temp_len} bytes)")`.

<!-- course:exercise 17-drop-and-cleanup/1-scope-and-early-drop -->

### Exercise 2: Drop Order and Cloning Out of a Reference

Implement two functions:
- `describe_drop_order(first: &str, second: &str) -> String`: given the
  names of two local variables declared in order (`first`, then `second`)
  inside the same scope, return `format!("drop {second}, then {first}")`.
- `clone_entry_name(entry: &(String, i32), suffix: &str) -> String`: clone
  the `String` in `entry.0` (avoiding `E0507`), append `suffix` to the
  clone, and return it.

<!-- course:exercise 17-drop-and-cleanup/2-drop-order-and-raii -->

### Exercise 3: Fix Moving Out of a Shared Reference (`E0507`)

This starter fails to compile with error `E0507` because `pair` is a shared
reference (`&(String, i32)`), so returning `pair.0` attempts to move a
non-`Copy` `String` out from behind a reference. Run
`cargo check -p x17-3-e0507-fix-move-from-ref`, read the error, and return
`pair.0.clone()` so the caller keeps ownership of its own `String`.

<!-- course:exercise 17-drop-and-cleanup/3-e0507-fix-move-from-ref -->
