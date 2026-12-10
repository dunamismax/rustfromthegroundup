# Lesson 62: Miri and Undefined Behavior

> **What you'll learn:** what undefined behavior really means in Rust, the core UB hazards (aliasing/Stacked Borrows, dangling pointers, uninitialized memory, out-of-bounds access), installing and running Miri on Lesson 54 and Lesson 62, initializing arrays soundly with `MaybeUninit`, and watching Miri catch an opt-in aliasing UB bug that `rustc` cannot detect.
>
> **Before you start:** [Lesson 54: Unsafe Rust](54-unsafe-rust.md) and [Lesson 58: Memory Layout and Performance](58-memory-layout-and-performance.md).

In safe Rust, passing tests give you strong confidence that your program will
not corrupt memory. In `unsafe` Rust, passing `cargo test` proves almost
nothing about **soundness**: a function with **undefined behavior** (UB) can
compile without a single warning, pass every unit test on your laptop, and
silently miscompile under `--release`.

## What Undefined Behavior Really Means

Undefined behavior does **not** mean "the CPU prints an error and stops." It
means your code violated an invariant that LLVM assumes **never** occurs. Once
UB happens, the optimizer is free to assume the branch is unreachable, fold
values inconsistently, or corrupt unrelated memory.

Four UB categories show up most often in `unsafe` Rust:

1. **Aliasing violations (`Stacked Borrows`):** creating two simultaneous
   `&mut T` references to the same location, or writing through an older raw
   pointer after a newer `&mut` borrow invalidated its permission.
2. **Dangling pointers:** dereferencing a pointer after its stack variable or
   heap allocation has already been dropped or freed.
3. **Uninitialized memory:** reading bytes that were never written (use
   **`MaybeUninit<T>`** and only call `assume_init()` once every byte is
   initialized).
4. **Out-of-bounds or misaligned pointer accesses.**

## Installing and Running Miri

Miri is an interpreter for Rust's mid-level intermediate representation (MIR)
that runs your unit tests dynamically while tracking every allocation's bounds,
initialization state, and borrow stack. Because Miri ships on nightly, install
the course's pinned nightly toolchain once:

```sh
rustup toolchain install nightly-2026-12-06 --component miri --component rust-src
```

Then verify both Lesson 54's unsafe helpers and Lesson 62's default build:

```sh
cargo +nightly-2026-12-06 miri test -p l54-unsafe-rust
cargo +nightly-2026-12-06 miri test -p l62-miri-and-undefined-behavior
```

Every test in both lessons passes under Miri with zero UB.

## Watching Miri Catch Real Aliasing UB (`--features ub-demo`)

Lesson 62 includes a deliberately broken function (`aliasing_ub_broken`) gated
behind `--features ub-demo` so the default build stays 100% sound. It derives a
raw pointer `p1` from `&mut value`, then takes a fresh `r2 = &mut value`,
writes `*r2 = 20`, and finally writes `*p1 = 30`.

- Under ordinary `cargo test -p l62-miri-and-undefined-behavior --features ub-demo`,
  the test compiles cleanly and **passes**!
- Under Miri:

```sh
cargo +nightly-2026-12-06 miri test -p l62-miri-and-undefined-behavior --features ub-demo
```

Miri immediately aborts at `*p1 = 30` with an **Undefined Behavior** diagnostic
explaining that `p1`'s borrow tag was invalidated when `r2` asserted exclusive
access under **Stacked Borrows**.

## Full Source

```rust,noplayground
{{#include ../../lessons/62-miri-and-undefined-behavior/src/main.rs}}
```

## Run It

Normal (sound) run:

```sh
cargo run -p l62-miri-and-undefined-behavior
```

You should see:

```text
Sound pointer swap: [10, 40, 30, 20]
Sound MaybeUninit squares: [0, 1, 4, 9, 16]
Sound checked read: Some(30), out-of-bounds: None
Miri ub-demo feature enabled: false
```

Run Miri on both the sound default build and the deliberately broken `ub-demo`
feature:

```sh
cargo +nightly-2026-12-06 miri test -p l62-miri-and-undefined-behavior
cargo +nightly-2026-12-06 miri test -p l62-miri-and-undefined-behavior --features ub-demo
```

## Check Yourself

<!-- course:quiz 62-miri-and-undefined-behavior -->

## Try It Yourself

### Exercise 1: Sound Initialization with `MaybeUninit`

Implement `init_arithmetic_seq<const N: usize>(start: i32, step: i32) -> [i32; N]`
using `[MaybeUninit<i32>; N]`: write `start + (idx as i32) * step` into
every slot `0..N`, then convert the fully initialized slots into `[i32; N]`
using `assume_init()` with a `// SAFETY:` comment.

<!-- course:exercise 62-miri-and-undefined-behavior/1-maybe-uninit-fill -->

### Exercise 2: Sound Disjoint Mutable References

Implement `get_two_mut<T>(slice: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)>`.
Return `None` if `i == j` (to prevent aliasing `&mut T` undefined behavior!)
or if either index is out of bounds. Otherwise return `Some((&mut slice[i], &mut slice[j]))`
derived soundly from a single base `as_mut_ptr()`.

<!-- course:exercise 62-miri-and-undefined-behavior/2-sound-pair-mut -->

### Exercise 3: Overflow-Proof Subslice Extraction (100% Safe Rust)

Implement `checked_subslice<T>(slice: &[T], start: usize, len: usize) -> Option<&[T]>`
in 100% safe Rust without panicking or overflowing `start + len` even when
callers pass `usize::MAX`.

<!-- course:exercise 62-miri-and-undefined-behavior/3-safe-slice-bounds -->
