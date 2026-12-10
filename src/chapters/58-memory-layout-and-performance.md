# Lesson 58: Memory Layout and Performance

> **What you'll learn:** inspecting sizes and alignment with `size_of` and `align_of`, struct padding and automatic field reordering vs `#[repr(C)]`, enum niche optimization, `Vec` growth and preallocation, avoiding heap allocations with `Cow<'_, str>` and buffer reuse, and measuring with `Instant` and `std::hint::black_box`.
>
> **Before you start:** [Lesson 10: Stack and Heap](10-stack-and-heap.md), [Lesson 24: Vectors](24-vectors.md), and [Lesson 55: Calling C from Rust](55-calling-c-from-rust.md).

You do not need `unsafe` to write fast Rust -- most real-world speedups come
from keeping data compact in CPU caches and eliminating unnecessary heap
allocations. In this final lesson of Part 7 you look directly at how Rust lays
values out in memory and how to verify performance improvements with real
measurements.

## Size, Alignment, and Padding

Every type has a byte size (`std::mem::size_of::<T>()`) and an **alignment**
(`std::mem::align_of::<T>()`). Because CPUs expect multi-byte types like `u64`
at addresses divisible by 8, the compiler inserts unused **padding** bytes
between fields and at the end of a struct:

- In a `#[repr(C)]` struct (Lessons 55-56), fields must remain in declaration
  order: `(u8, u64, u8)` takes **24 bytes** (`1 + 7 pad + 8 + 1 + 7 pad`),
  whereas ordering fields largest-to-smallest `(u64, u8, u8)` takes only
  **16 bytes**.
- In a normal Rust struct (default `repr(Rust)`), `rustc` is free to reorder
  fields automatically, shrinking `RustReordered` from 24 bytes down to 16
  bytes for you.

## Niche Optimization

Some Rust types have invalid bit patterns (called *niches*): `bool` only uses
`0` and `1`, `NonZeroU32` forbids `0`, and references `&T` are never null.
Through **niche optimization**, `rustc` encodes `Option::None` inside that
unused bit pattern so `Option<bool>` is still 1 byte, `Option<NonZeroU32>` is
still 4 bytes, and `Option<&u64>` is the exact same size as `&u64`.

## `Vec` Growth, Buffer Reuse, and `Cow<'_, str>`

Heap allocations are orders of magnitude slower than stack work:

1. **Preallocate `Vec` when you know the length:** `Vec::new()` starts at
   capacity `0` (zero allocation) and repeatedly grows and copies its buffer as
   you push. `Vec::with_capacity(n)` reserves the full buffer once so the push
   loop triggers **zero** reallocations.
2. **Reuse scratch buffers:** Calling `buf.clear()` inside a loop resets
   `len()` to `0` while keeping the heap `capacity()` allocated for the next
   iteration.
3. **Copy-on-write (`Cow<'a, str>`):** `std::borrow::Cow` lets functions like
   `collapse_whitespace` return `Cow::Borrowed(input)` with zero allocation
   when the input is already clean, and `Cow::Owned(String)` only when a
   rewrite is genuinely required.

## Measure Before Optimizing

Never guess whether an optimization helped. Wrap inputs and outputs in
`std::hint::black_box` when timing with `std::time::Instant` so the compiler
cannot optimize away the work you meant to measure, and always benchmark in
`--release` mode (Lesson 61 dives deep into benchmarking and profiling).

## Full Source

```rust,noplayground
{{#include ../../lessons/58-memory-layout-and-performance/src/main.rs}}
```

## Run It

```sh
cargo run -p l58-memory-layout-and-performance
```

You should see output similar to (exact timing varies by machine):

```text
Layout sizes: UnpackedC = 24 B (align 8), PackedC = 16 B (align 8), RustReordered = 16 B
Niche sizes: Option<bool> = 1 B, Option<NonZeroU32> = 4 B, Option<&u64> == &u64 (true)
Vec growth for 1000 items: naive transitions = 9 (cap 1024), preallocated transitions = 0 (cap 1000)
Cow clean borrowed = true, dirty owned = true ("hello world")
Buffer reuse rendered 3 lines with final capacity >= 32 (26 total bytes)
Measured batch (black_box checksum = 333283335000) in ...
```

Run the lesson's tests with:

```sh
cargo test -p l58-memory-layout-and-performance
```

## Check Yourself

<!-- course:quiz 58-memory-layout-and-performance -->

## Try It Yourself

### Exercise 1: Eliminate Padding in a `#[repr(C)]` Struct

`PacketHeader` uses `#[repr(C)]`, so the compiler cannot reorder its fields
automatically. Because its small and large fields alternate, it currently
occupies 32 bytes instead of 16. Reorder the five fields inside
`PacketHeader` (keeping `#[repr(C)]` and every field name and type intact)
so `std::mem::size_of::<PacketHeader>() == 16`.

<!-- course:exercise 58-memory-layout-and-performance/1-pack-repr-c-struct -->

### Exercise 2: Zero-Allocation Sanitizing with `Cow`

Implement `sanitize_identifier` so it inspects `input`: if every character
is ASCII alphanumeric (`ch.is_ascii_alphanumeric()`) or `'_'`, return
`Cow::Borrowed(input)` without allocating. Otherwise return
`Cow::Owned(...)` with every disallowed character replaced by `'_'`.

<!-- course:exercise 58-memory-layout-and-performance/2-cow-sanitize -->

### Exercise 3: Preallocating a `Vec` with Zero Reallocations

Implement `build_squares` so it preallocates a `Vec<u64>` with
`Vec::with_capacity(n)`, pushes `i * i` for `i` in `0..n`, tracks how many
times `vec.capacity()` changed during the push loop, and returns
`(vec, reallocations)` with `reallocations == 0`.

<!-- course:exercise 58-memory-layout-and-performance/3-preallocated-vec -->
