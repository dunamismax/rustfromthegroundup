# Lesson 13: Mutable References

> **What you'll learn:** borrowing data with write access using `&mut T`, dereferencing with `*` to update values, the borrow checker's "many readers OR one writer" rule (`E0499` and `E0502`), and how borrows end at their last use.
>
> **Before you start:** [Lesson 12: Borrowing](12-borrowing.md).

In Lesson 12, `&T` gave read-only access and attempting to mutate through it
failed with `E0596`. When a function needs to change the caller's value in
place without taking ownership, Rust provides **mutable references**
(`&mut T`) -- guarded by one rule that prevents data races and dangling
pointers at compile time.

## Borrowing With Permission to Mutate (`&mut T`)

Creating a mutable reference requires two things:

1. The owner must be declared `mut` (`let mut message = ...`).
2. Both the call site and the parameter write `&mut`
   (`append_exclaim(&mut message)`).

```text
BEFORE calling `append_exclaim(&mut msg)`:
STACK (main frame)                     HEAP
+--------------------+                 +---+---+---+---+---+
| mut msg: String    |                 | H | e | l | l | o |
|   ptr  ------------+---------------->|   |   |   |   |   |
|   len = 5, cap = 5 |                 +---+---+---+---+---+
+--------------------+

DURING `append_exclaim(text: &mut String)` (sole writer; may reallocate!):
STACK                                  HEAP (resized in place)
+--------------------+
| append_exclaim()   |
|   text: &mut -----+--+
+--------------------+ |
| main() frame       | v               +---+---+---+---+---+---+
|   mut msg: String <-+                | H | e | l | l | o | ! |
|     ptr -----------+---------------->|   |   |   |   |   |   |
|     len=6, cap>=6  |                 +---+---+---+---+---+---+
+--------------------+
```

When `append_exclaim` returns, `main` still owns `msg`, and its heap buffer now
contains the updated bytes.

## Dereferencing With `*`

Method calls such as `text.push('!')` follow references automatically. When
you assign to a primitive or array element behind `&mut`, use `*` to
**dereference** the reference:

```rust,noplayground
fn add_bonus(score: &mut i32, bonus: i32) {
    *score += bonus;
}
```

## The Borrow Rule: Many Readers OR One Writer

Rust's **borrow checker** enforces one rule at every point in your program. For
a given value you may have **either**:

- any number of shared references (`&T`) -- *many readers*, **or**
- at most **one** mutable reference (`&mut T`) -- *one writer*,

never both at the same time, and never two active `&mut T` references at once.

Look at why: if a writer grows a `String` past its capacity, `String` allocates
a new heap buffer and frees the old one. Any simultaneous reader would be left
pointing at freed memory:

```text
DANGEROUS (FORBIDDEN by the borrow checker):
+-------------------+
| reader: &String --+----> old heap buffer [FREED! dangling pointer!]
+-------------------+
| writer: &mut -----+----> updates `msg` to point at NEW heap buffer
+-------------------+
```

## When Does a Borrow End?

A borrow lasts only until the reference's **last use**, not until the closing
`}` of the block. Once all shared readers have finished their last use, you can
immediately take `&mut` in the same scope:

```text
TIMELINE inside `main`:
  let r1 = &status;                  <-- shared borrow starts
  let r2 = &status;                  <-- second shared borrow starts
  println!("{r1} / {r2}");           <-- last use of `r1` and `r2` (ALL readers done!)
  let writer = &mut status;          <-- safe! zero readers remain
  append_status_tag(writer, "go");   <-- sole writer mutates `status`
```

## When the compiler says no

### Two Overlapping Mutable Borrows (`E0499`)

Creating two `&mut` references to the same value and using both of them fails
to compile:

```rust,noplayground
{{#include ../../lessons/13-mutable-references/compile_fail/E0499-two-mutable-borrows.rs}}
```

The compiler rejects this with error code
[`E0499`](https://doc.rust-lang.org/error_codes/E0499.html):

```text
{{#include ../../lessons/13-mutable-references/compile_fail/E0499-two-mutable-borrows.txt}}
```

Fix it by finishing all uses of `first` before creating `second`, so only one
mutable borrow is active at a time.

### Mixing a Shared Borrow and a Mutable Borrow (`E0502`)

Keeping a shared reader alive across a mutable borrow also fails to compile:

```rust,noplayground
{{#include ../../lessons/13-mutable-references/compile_fail/E0502-shared-and-mutable-borrow.rs}}
```

The compiler rejects this with error code
[`E0502`](https://doc.rust-lang.org/error_codes/E0502.html):

```text
{{#include ../../lessons/13-mutable-references/compile_fail/E0502-shared-and-mutable-borrow.txt}}
```

Fix it by finishing every read through `reader` *before* creating `writer`, or
by taking a fresh `&text` borrow after `writer` finishes.

## Full Source

```rust,noplayground
{{#include ../../lessons/13-mutable-references/src/main.rs}}
```

## Run It

```sh
cargo run -p l13-mutable-references
```

You should see:

```text
After append_exclaim: Hello, Rust!
After add_bonus: score = 25
Clamped scores: [10, 100, 75, 100, 40]
Readers saw 'Ready' (5 bytes) and 'Ready'
Writer updated status to 'Ready [go]'
```

Run the lesson's tests with:

```sh
cargo test -p l13-mutable-references
```

## Check Yourself

<!-- course:quiz 13-mutable-references -->

## Try It Yourself

### Exercise 1: Mutate Strings and Arrays in Place

Implement two functions that modify borrowed data through `&mut`:
- `append_tag(text: &mut String, tag: &str)`: append `" ["`, `tag`, and
  `"]"` to the end of `text` in place.
- `double_all(values: &mut [i32; 4])`: double every element of the borrowed
  4-element array in place.

<!-- course:exercise 13-mutable-references/1-mutate-in-place -->

### Exercise 2: Dereference and Update Numbers

Implement two functions that use `*` to read and write through `&mut`:
- `increment_capped(counter: &mut u32, max_value: u32) -> bool`: if
  `*counter < max_value`, add `1` to `*counter` and return `true`;
  otherwise leave `*counter` unchanged and return `false`.
- `transfer(from: &mut i32, to: &mut i32, amount: i32) -> bool`: if
  `amount > 0` and `*from >= amount`, subtract `amount` from `*from`, add
  `amount` to `*to`, and return `true`; otherwise leave both unchanged and
  return `false`.

<!-- course:exercise 13-mutable-references/2-deref-and-transfer -->

### Exercise 3: Fix Two Overlapping Mutable Borrows (`E0499`)

This starter fails to compile with error `E0499` because `first` and
`second` both borrow `banner` mutably at the same time. Run
`cargo check -p x13-3-e0499-fix-double-mut`, read the error, and reorder
the lines so `first`'s borrow finishes before `second` is created.

<!-- course:exercise 13-mutable-references/3-e0499-fix-double-mut -->
