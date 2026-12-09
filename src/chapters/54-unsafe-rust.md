# Lesson 54: Unsafe Rust

> **What you'll learn:** the five exact operations `unsafe` unlocks, why `unsafe` never disables the borrow checker, creating and dereferencing raw pointers (`*const T` and `*mut T`), documenting `// SAFETY:` invariants, wrapping `unsafe` inside a sound safe API, and checking unsafe code with Miri.
>
> **Before you start:** [Lesson 14: Slices](14-slices.md), [Lesson 36: Smart Pointers](36-smart-pointers.md), and [Lesson 50: `Send` and `Sync`](50-send-and-sync.md).

Up to this point, every lesson in this course has enforced
`unsafe_code = "forbid"` at the workspace level. In Part 7 you look beneath
that safety fence to see how Rust's standard library (types like `Vec`, `Arc`,
and `slice::split_at_mut`) and C interoperability are actually built.

## What `unsafe` Allows -- and What It Does Not

**Unsafe Rust** does **not** disable the borrow checker, type checker, or
slice bounds checks. Inside an `unsafe { ... }` block, ordinary `&T` and
`&mut T` references obey the exact same rules they always do.

Instead, `unsafe` unlocks exactly five low-level operations that the compiler
cannot prove safe on its own:

1. Dereferencing a **raw pointer** (`*const T` or `*mut T`).
2. Calling an `unsafe fn` (including foreign C functions in Lesson 55).
3. Reading or writing a `static mut` variable.
4. Implementing an `unsafe trait` (such as `Send` or `Sync`).
5. Accessing fields of a `union`.

Whenever you enter an `unsafe` block, responsibility for upholding the
**safety invariant** shifts from `rustc` to you. Breaking that invariant
causes **undefined behavior** -- the compiler is allowed to assume UB never
happens, so any violation can silently corrupt memory or produce nonsensical
results.

## Raw Pointers and `// SAFETY:` Invariants

Creating a raw pointer with Rust 2024's `&raw const x` or `&raw mut x` (or
`slice.as_ptr()` / `slice.as_mut_ptr()`) is completely safe. Only
*dereferencing* a raw pointer requires `unsafe`.

Because every `unsafe` block is a promise you make to the compiler and to
future readers, this course follows two strict rules:

- Override `unsafe_code = "forbid"` only in the specific packages that need it
  (Lessons 54-56 and 62), with a comment in `Cargo.toml`.
- Put a `// SAFETY:` comment directly above every `unsafe` block explaining
  *why* every precondition holds.

## Wrapping `unsafe` in a Sound Safe API

The real power of `unsafe` is **encapsulation**. A safe function that uses
`unsafe` internally is **sound** if no possible sequence of safe calls can
ever cause undefined behavior:

- `split_at_mut_custom` checks `assert!(mid <= len)` *before* calling
  `slice::from_raw_parts_mut` twice on disjoint sub-ranges of the same slice.
- `swap_indices` verifies both indices are in bounds and delegates to
  `std::ptr::swap`, which explicitly permits overlapping pointers (`a == b`).
- `read_unchecked` is marked `unsafe fn` with a `# Safety` section documenting
  its `index < slice.len()` precondition; `checked_read` enforces that check
  and exposes a safe `Option<i32>` API.

You can dynamically check all of these `unsafe` blocks for aliasing, alignment,
and out-of-bounds bugs using **Miri** (explored in full in Lesson 62):

```sh
cargo +nightly-2026-12-06 miri test -p l54-unsafe-rust
```

## When the compiler says no

### `E0133`: dereference of raw pointer requires `unsafe`

```rust,noplayground
{{#include ../../lessons/54-unsafe-rust/compile_fail/E0133-raw-pointer-deref.rs}}
```

The compiler rejects this with `E0133`:

```text
{{#include ../../lessons/54-unsafe-rust/compile_fail/E0133-raw-pointer-deref.txt}}
```

**The fix:** Verify that `ptr` is non-null, aligned, and points to a live,
initialized `i32`, then wrap only `*ptr` in an `unsafe` block with a
`// SAFETY:` comment stating that invariant.

## Full Source

```rust,noplayground
{{#include ../../lessons/54-unsafe-rust/src/main.rs}}
```

## Run It

```sh
cargo run -p l54-unsafe-rust
```

You should see:

```text
Raw pointer read/write: before = 10, after = 25
Custom split_at_mut: left = [1, 2], right = [3, 4, 5]
Swapped indices (1, 4): [10, 50, 30, 40, 20]
Checked unsafe read: index 2 = Some(30), index 9 = None
```

Run the lesson's tests (and verify every `unsafe` block under Miri):

```sh
cargo test -p l54-unsafe-rust
cargo +nightly-2026-12-06 miri test -p l54-unsafe-rust
```

## Check Yourself

<!-- course:quiz 54-unsafe-rust -->

## Try It Yourself

### Exercise 1: Three-Way Mutable Split

Write `split_three_mut` so it splits a mutable slice `values` into three
non-overlapping mutable slices: `0..first`, `first..second`, and
`second..values.len()`. Return `None` if `first > second` or
`second > values.len()`. Use `slice::from_raw_parts_mut` inside an `unsafe`
block with a `// SAFETY:` comment explaining why the three sub-slices are
valid and disjoint.

<!-- course:exercise 54-unsafe-rust/1-split-three-mut -->

### Exercise 2: Wrapping an `unsafe fn` Safely

Implement `get_unchecked_copy` as an `unsafe fn` that reads `slice[index]`
via `slice.as_ptr().add(index)` inside an explicit `unsafe` block with a
`// SAFETY:` comment. Then implement the safe wrapper `get_checked_copy` so
it verifies `index < slice.len()` before calling `get_unchecked_copy`,
returning `None` when out of bounds.

<!-- course:exercise 54-unsafe-rust/2-unsafe-fn-wrapper -->

### Exercise 3: Fix `E0133` Missing `unsafe` Block

This function creates a raw pointer to a local integer and dereferences it
without an `unsafe` block, causing `E0133`. Fix the code by wrapping only
the dereference in an `unsafe` block and adding a `// SAFETY:` comment
explaining why the pointer is valid.

<!-- course:exercise 54-unsafe-rust/3-e0133-missing-unsafe -->
