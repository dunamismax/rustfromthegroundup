# Lesson 15: Copy and Clone

> **What you'll learn:** which types duplicate implicitly on the stack (`Copy`), what `.clone()` allocates on the heap (deep copy), when cloning is the right choice versus borrowing, and why moving a borrowed value fails with `E0505`.
>
> **Before you start:** [Lesson 11: Ownership and Moves](11-ownership-and-moves.md) and [Lesson 14: Slices](14-slices.md).

In Lesson 11 you saw that assigning a `String` moves ownership while assigning
an `i32` leaves both variables valid. This lesson explains the exact rule
behind that split -- **`Copy`** versus **`Clone`** -- and when each one fits.

## Implicit `Copy` on the Stack

Types that live entirely on the stack and need no special cleanup are **`Copy`**
types:

- all integer types (`i32`, `u8`, `usize`, ...), floating-point types (`f32`,
  `f64`), `bool`, and `char`;
- shared references (`&T` and `&str`) -- copying a reference copies only the
  pointer, never the underlying data;
- tuples and arrays whose elements are *all* `Copy` (such as `(i32, bool)` or
  `[i32; 3]`, but **not** `(i32, String)`).

```text
BEFORE `let mut b = a;` (`i32` is `Copy`):
STACK
+---------------+
| a: i32 = 42   |
+---------------+

AFTER `let mut b = a; b += 8;` (cheap bitwise stack copy -- zero heap work!):
STACK
+---------------+
| a: i32 = 42   |   <-- still valid and unchanged
| b: i32 = 50   |   <-- independent stack copy
+---------------+
```

## Explicit `Clone` (Deep Copy on the Heap)

A `String` owns a heap buffer, so Rust refuses to duplicate it silently. When
you truly want two independent owned copies, call `.clone()` to perform an
explicit **deep copy**:

```text
BEFORE `let mut edited = original.clone();`:
STACK                                  HEAP
+----------------------+               +---+---+---+---+---+---+---+---+
| original: String     |               | d | r | a | f | t |   | v | 1 |
|   ptr  --------------+-------------->|   |   |   |   |   |   |   |   |
|   len = 8, cap = 8   |               +---+---+---+---+---+---+---+---+
+----------------------+

AFTER `let mut edited = original.clone(); edited.push_str(" [final]");`:
STACK                                  HEAP (TWO independent allocations!)
+----------------------+               +---+---+---+---+---+---+---+---+
| original: String     |               | d | r | a | f | t |   | v | 1 |
|   ptr  --------------+-------------->|   |   |   |   |   |   |   |   |
|   len = 8, cap = 8   |               +---+---+---+---+---+---+---+---+
+----------------------+
| edited: String       |               +---+---+---+---+---+---+---+---+---+...
|   ptr  --------------+-------------->| d | r | a | f | t |   | v | 1 |   |...
|   len = 16, cap >=16 |               +---+---+---+---+---+---+---+---+---+...
+----------------------+
```

Because `.clone()` is written out explicitly, you can always see where your
program allocates fresh heap memory.

## When Cloning Is the Right Answer

Prefer borrowing (`&str`, `&[T]`) whenever a function only needs to read. Reach
for `.clone()` when:

1. you genuinely need two independent owned values that will diverge (like
   saving a snapshot before mutating a draft), or
2. a function requires ownership (`String`) while you still need your original
   value or an active borrow of it.

## When the compiler says no

Trying to move a `String` into a consuming function while a reference (`view`)
still borrows it fails to compile:

```rust,noplayground
{{#include ../../lessons/15-copy-and-clone/compile_fail/E0505-move-while-borrowed.rs}}
```

The compiler rejects this with error code
[`E0505`](https://doc.rust-lang.org/error_codes/E0505.html):

```text
{{#include ../../lessons/15-copy-and-clone/compile_fail/E0505-move-while-borrowed.txt}}
```

Fix it by changing `consume` to borrow `&str` when it only needs to read,
finishing all uses of `view` before moving `name`, or passing `name.clone()` if
`consume` genuinely needs its own owned `String`.

## Full Source

```rust,noplayground
{{#include ../../lessons/15-copy-and-clone/src/main.rs}}
```

## Run It

```sh
cargo run -p l15-copy-and-clone
```

You should see:

```text
Copy values stay independent: a = 42, b = 50; pair = (3, true)
Shifted copy of pair: (10, true)
Copied array stays untouched: orig[0] = 10, edited[0] = 99
Cloned strings have separate heap buffers (same pointer? false)
Original: 'draft v1', edited clone: 'draft v1 [final]'
Consumed clone length: 8, original still alive: 'draft v1'
```

Run the lesson's tests with:

```sh
cargo test -p l15-copy-and-clone
```

## Check Yourself

<!-- course:quiz 15-copy-and-clone -->

## Try It Yourself

### Exercise 1: Copy Tuples and Clone Strings

Implement two functions that contrast stack `Copy` with heap `.clone()`:
- `duplicate_pair(pair: (i32, i32)) -> ((i32, i32), (i32, i32))`: return
  two copies of `pair` in a nested tuple without calling `.clone()`.
- `fork_with_suffix(original: &str, suffix: &str) -> (String, String)`:
  build an owned `String` from `original`, clone it into a second owned
  `String`, append `suffix` to the clone only, and return both strings as
  `(original_owned, edited_clone)`.

<!-- course:exercise 15-copy-and-clone/1-copy-vs-clone -->

### Exercise 2: Snapshot Before Mutating (and Borrow When You Don't Need a Clone)

Implement two functions:
- `snapshot_and_append(draft: &mut String, addition: &str) -> String`:
  clone `draft` to save an independent snapshot BEFORE appending `addition`
  to `draft` in place, and return the snapshot.
- `repeat_borrowed(piece: &str, count: usize) -> String`: build and return
  a `String` containing `piece` repeated `count` times by borrowing `piece`
  with `push_str` (no `.clone()` needed).

<!-- course:exercise 15-copy-and-clone/2-snapshot-before-edit -->

### Exercise 3: Fix Moving a Value While It Is Borrowed (`E0505`)

This starter fails to compile with error `E0505` because `view` borrows
`note`, and `consume_len(note)` tries to move `note` while `view` is still
used on the `format!` line. Run
`cargo check -p x15-3-e0505-fix-move-while-borrowed`, read the error, and
pass `note.clone()` to `consume_len` so `note` stays owned while `view`
borrows it.

<!-- course:exercise 15-copy-and-clone/3-e0505-fix-move-while-borrowed -->
