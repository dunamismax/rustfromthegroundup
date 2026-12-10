//! # Lesson 58: Memory Layout and Performance
//!
//! Part 7: Under the Hood. First published 2026-12-09.
//!
//! Inspects struct sizes, alignment, padding, and enum niche optimization with
//! `std::mem::size_of` and `align_of`; observes `Vec` growth and preallocation;
//! avoids unnecessary heap allocations with buffer reuse and `Cow<'_, str>`;
//! and measures changes with `Instant` and `std::hint::black_box`.
//!
//! Run it with: `cargo run -p l58-memory-layout-and-performance`

use std::borrow::Cow;
use std::hint::black_box;
use std::mem::{align_of, size_of};
use std::num::NonZeroU32;
use std::time::{Duration, Instant};

// --- LESSON START ---

// Fast Rust starts with understanding how values sit in memory.
//
// Every type has a SIZE (`size_of::<T>()`) and an ALIGNMENT (`align_of::<T>()`),
// both in bytes. CPUs load a `u64` fastest (and on some hardware, only) from an
// address divisible by 8. To keep every field properly aligned, the compiler
// inserts unused PADDING bytes between fields and at the end of a struct.
//
// In `#[repr(C)]` structs (Lessons 55-56), fields MUST stay in declaration
// order:
//   UnpackedC: [u8][7 pad][u64 (8B)][u8][7 pad] = 24 bytes!
//   PackedC:   [u64 (8B)][u8][u8][6 pad]        = 16 bytes!
//
// For normal Rust structs (default `repr(Rust)`), the compiler is free to
// reorder fields automatically to minimize padding!

#[repr(C)]
struct UnpackedC {
    flag_a: u8,
    big: u64,
    flag_b: u8,
}

#[repr(C)]
struct PackedC {
    big: u64,
    flag_a: u8,
    flag_b: u8,
}

struct RustReordered {
    flag_a: u8,
    big: u64,
    flag_b: u8,
}

fn layout_summary() -> (usize, usize, usize, usize) {
    // Touch fields once so every field is actively constructed and read.
    let u = UnpackedC {
        flag_a: 1,
        big: 2,
        flag_b: 3,
    };
    let p = PackedC {
        big: u.big,
        flag_a: u.flag_a,
        flag_b: u.flag_b,
    };
    let r = RustReordered {
        flag_a: p.flag_a,
        big: p.big,
        flag_b: p.flag_b,
    };
    let _checksum = u64::from(r.flag_a) + r.big + u64::from(r.flag_b);

    (
        size_of::<UnpackedC>(),
        align_of::<UnpackedC>(),
        size_of::<PackedC>(),
        size_of::<RustReordered>(),
    )
}

// NICHE OPTIMIZATION: Some types have invalid bit patterns ("niches").
//   - `bool` only uses bit patterns 0 and 1, leaving 2..=255 unused.
//   - `NonZeroU32` forbids 0, leaving 0 unused.
//   - `&T` is never null, leaving address 0 unused.
// Rust stores `Option::None` inside that niche so `Option<T>` takes ZERO extra
// bytes!
fn niche_summary() -> (usize, usize, bool) {
    (
        size_of::<Option<bool>>(),
        size_of::<Option<NonZeroU32>>(),
        size_of::<Option<&u64>>() == size_of::<&u64>(),
    )
}

// --- How `Vec` grows ---
//
// `Vec::new()` starts with capacity 0 (zero heap allocation). As you push
// elements, it allocates and typically doubles capacity each time it runs out
// of room. When you know the final length up front, `Vec::with_capacity(n)`
// performs a single allocation and zero reallocations during the push loop.
fn count_vec_reallocations(count: usize, preallocate: bool) -> (usize, usize) {
    let mut vec = if preallocate {
        Vec::with_capacity(count)
    } else {
        Vec::new()
    };
    let mut prev_cap = vec.capacity();
    let mut transitions = 0;

    for i in 0..count {
        vec.push(i);
        let cap = vec.capacity();
        if cap != prev_cap {
            transitions += 1;
            prev_cap = cap;
        }
    }
    (transitions, vec.capacity())
}

// --- Avoiding allocations with `Cow<'a, str>` ---
//
// COPY-ON-WRITE (`std::borrow::Cow<'a, str>`) lets a function return a
// zero-allocation `Cow::Borrowed(&'a str)` on the common "already clean" path
// and allocate a `Cow::Owned(String)` ONLY when a rewrite is actually needed.
fn collapse_whitespace(input: &str) -> Cow<'_, str> {
    let needs_rewrite = input.contains('\t') || input.contains("  ");
    if !needs_rewrite {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(input.len());
    let mut prev_space = false;
    for ch in input.chars() {
        if ch == ' ' || ch == '\t' {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    Cow::Owned(out)
}

// --- Avoiding allocations by reusing a scratch buffer ---
//
// Instead of allocating a brand-new `String` on every loop iteration, keep one
// `String` outside the loop and call `buf.clear()` each iteration (`clear()`
// resets `len` to 0 while keeping the allocated `capacity()` intact!).
fn format_lines_reusing_buffer(items: &[(&str, u32)]) -> (usize, usize) {
    let mut buf = String::with_capacity(32);
    let mut total_bytes = 0;
    for (name, score) in items {
        buf.clear();
        buf.push_str(name);
        buf.push_str(": ");
        buf.push_str(&score.to_string());
        total_bytes += buf.len();
    }
    (total_bytes, buf.capacity())
}

// --- Measure before optimizing ---
//
// Never guess what is faster -- measure! Wrap inputs and outputs in
// `std::hint::black_box` so the compiler cannot constant-fold away the work
// you are trying to time. (Always run serious benchmarks in `--release` mode;
// Lesson 61 covers rigorous benchmarking and profiling.)
fn measure_sum_of_squares(n: usize) -> (u64, Duration) {
    let start = Instant::now();
    let limit = black_box(n);
    let mut sum = 0_u64;
    for i in 0..limit {
        let x = i as u64;
        sum = sum.wrapping_add(x.wrapping_mul(x));
    }
    let checksum = black_box(sum);
    (checksum, start.elapsed())
}

fn main() {
    let (unpacked, align, packed, rust_size) = layout_summary();
    println!(
        "Layout sizes: UnpackedC = {unpacked} B (align {align}), PackedC = {packed} B (align {align}), RustReordered = {rust_size} B"
    );

    let (opt_bool, opt_nz, opt_ref_same) = niche_summary();
    println!(
        "Niche sizes: Option<bool> = {opt_bool} B, Option<NonZeroU32> = {opt_nz} B, Option<&u64> == &u64 ({opt_ref_same})"
    );

    let (naive_grow, naive_cap) = count_vec_reallocations(1_000, false);
    let (pre_grow, pre_cap) = count_vec_reallocations(1_000, true);
    println!(
        "Vec growth for 1000 items: naive transitions = {naive_grow} (cap {naive_cap}), preallocated transitions = {pre_grow} (cap {pre_cap})"
    );

    let clean = collapse_whitespace("already clean");
    let dirty = collapse_whitespace("hello\t  world");
    println!(
        "Cow clean borrowed = {}, dirty owned = {} ({:?})",
        matches!(clean, Cow::Borrowed(_)),
        matches!(dirty, Cow::Owned(_)),
        dirty.as_ref()
    );

    let entries = [("ada", 98), ("grace", 100), ("linus", 95)];
    let (total_bytes, cap) = format_lines_reusing_buffer(&entries);
    println!(
        "Buffer reuse rendered {} lines with final capacity >= {cap} ({total_bytes} total bytes)",
        entries.len()
    );

    let (checksum, elapsed) = measure_sum_of_squares(10_000);
    println!("Measured batch (black_box checksum = {checksum}) in {elapsed:?}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. Struct fields are aligned to their type's `align_of::<T>()`; default
//    `repr(Rust)` reorders fields to shrink padding, while `#[repr(C)]` keeps
//    declaration order (order largest-to-smallest in C structs to save space).
// 2. Niche optimization lets `Option<&T>`, `Option<NonZeroU32>`, and
//    `Option<bool>` add zero extra bytes over their inner type.
// 3. `Vec::new()` does not allocate until the first push; use
//    `Vec::with_capacity(n)` when the size is known to avoid reallocations.
// 4. Use `Cow<'_, str>` to avoid heap allocation on already-clean inputs, and
//    reuse scratch buffers with `.clear()` inside hot loops.
// 5. Measure before optimizing, using `std::hint::black_box` and `--release`
//    builds so timing numbers reflect real work.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_sizes_and_niches_match_expected_layout() {
        let (unpacked, align, packed, rust_size) = layout_summary();
        assert_eq!(align, 8);
        assert_eq!(unpacked, 24);
        assert_eq!(packed, 16);
        assert_eq!(rust_size, 16);

        let (opt_bool, opt_nz, opt_ref_same) = niche_summary();
        assert_eq!(opt_bool, 1);
        assert_eq!(opt_nz, 4);
        assert!(opt_ref_same);
    }

    #[test]
    fn preallocating_vec_eliminates_growth_reallocations() {
        let (naive_transitions, _) = count_vec_reallocations(1_000, false);
        let (pre_transitions, pre_cap) = count_vec_reallocations(1_000, true);
        assert!(naive_transitions > 1);
        assert_eq!(pre_transitions, 0);
        assert!(pre_cap >= 1_000);
    }

    #[test]
    fn cow_borrows_clean_input_and_allocates_only_when_rewriting() {
        let clean = collapse_whitespace("hello world");
        assert!(matches!(clean, Cow::Borrowed("hello world")));

        let dirty = collapse_whitespace("hello\t  world");
        assert!(matches!(dirty, Cow::Owned(_)));
        assert_eq!(dirty.as_ref(), "hello world");
    }

    #[test]
    fn buffer_reuse_preserves_capacity_and_counts_bytes() {
        let (total, cap) = format_lines_reusing_buffer(&[("a", 1), ("bc", 23)]);
        // "a: 1" (4) + "bc: 23" (6) = 10
        assert_eq!(total, 10);
        assert!(cap >= 32);
    }

    #[test]
    fn measured_batch_computes_exact_sum_of_squares() {
        // 0^2 + 1^2 + 2^2 + 3^2 + 4^2 = 30
        let (sum, _elapsed) = measure_sum_of_squares(5);
        assert_eq!(sum, 30);
    }
}
