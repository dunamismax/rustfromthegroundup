//! # Lesson 62: Miri and Undefined Behavior
//!
//! Part 8: The Toolsmith Path. First published 2026-12-10.
//!
//! In safe Rust, the compiler makes undefined behavior impossible. The moment
//! you write `unsafe`, subtle bugs like aliasing references, dangling pointers,
//! or reading uninitialized memory can slip past `rustc` and appear to "work"
//! on your machine -- until an optimization breaks them silently. In this
//! lesson you learn what undefined behavior really means, verify sound `unsafe`
//! code (including Lesson 54's helpers) with Miri, and run an opt-in
//! `--features ub-demo` variant so you can watch Miri catch real aliasing UB
//! that the compiler cannot see.
//!
//! Run normally (100% sound):
//!   `cargo run -p l62-miri-and-undefined-behavior`
//! Verify sound code with Miri (pinned nightly):
//!   `cargo +nightly-2026-12-06 miri test -p l54-unsafe-rust`
//!   `cargo +nightly-2026-12-06 miri test -p l62-miri-and-undefined-behavior`
//! Watch Miri catch deliberate aliasing UB:
//!   `cargo +nightly-2026-12-06 miri test -p l62-miri-and-undefined-behavior --features ub-demo`

use std::mem::MaybeUninit;
use std::ptr;

// --- LESSON START ---

// What does UNDEFINED BEHAVIOR actually mean?
//
// It does NOT mean "the program crashes cleanly." It means the program broke a
// rule that LLVM assumes NEVER happens. Because the optimizer trusts those
// rules, UB can cause wrong results, skipped bounds checks, or crashes that
// only appear in `--release` builds or on a different CPU.
//
// Rust's most common UB hazards inside `unsafe` blocks are:
//   1. ALIASING violations: creating two active `&mut T` references to the
//      same memory, or using a raw pointer whose borrow permission was
//      invalidated by a later `&mut` reborrow (tracked by Miri's STACKED
//      BORROWS model).
//   2. A DANGLING POINTER: dereferencing a pointer after its stack frame or
//      heap allocation was freed (use-after-free).
//   3. Reading uninitialized bytes (such as calling `assume_init()` on an
//      unwritten `MaybeUninit<T>`).
//   4. Out-of-bounds pointer dereference or misaligned reads/writes.
//
// Installing Miri on the course's pinned nightly toolchain:
//   rustup toolchain install nightly-2026-12-06 --component miri --component rust-src

// =========================================================================
// 1. Sound raw-pointer swap (respecting STACKED BORROWS provenance)
// =========================================================================
//
// Derive BOTH raw pointers from a single `values.as_mut_ptr()` call before
// writing through either one. Notice we never create two overlapping `&mut`
// references, and we bounds-check both indices before entering `unsafe`.

fn swap_sound<T>(values: &mut [T], i: usize, j: usize) -> bool {
    if i >= values.len() || j >= values.len() {
        return false;
    }

    let base: *mut T = values.as_mut_ptr();

    // SAFETY:
    // - Both `i` and `j` are strictly less than `values.len()`, so `base.add(i)`
    //   and `base.add(j)` are within the same slice allocation, aligned, and
    //   point to initialized `T` values.
    // - Both pointers share the single root provenance of `base`, so swapping
    //   them does not violate Stacked Borrows aliasing rules.
    // - `ptr::swap` explicitly allows `i == j` (identical pointers).
    unsafe {
        ptr::swap(base.add(i), base.add(j));
    }
    true
}

// =========================================================================
// 2. Initializing arrays soundly with `MAYBEUNINIT`
// =========================================================================
//
// `std::mem::MaybeUninit<T>` tells the compiler: "this memory might not hold a
// valid `T` yet, so do not assume it is initialized and do not run `Drop`."
// Only after EVERY element `0..N` has been written is it sound to call
// `assume_init()`.

fn init_squares_sound<const N: usize>() -> [usize; N] {
    let mut slots: [MaybeUninit<usize>; N] = [const { MaybeUninit::uninit() }; N];

    for (idx, slot) in slots.iter_mut().enumerate() {
        slot.write(idx * idx);
    }

    // SAFETY: The loop above visited every index `0..N` and initialized every
    // `MaybeUninit<usize>` slot with `slot.write(...)`, so all `N` elements
    // are fully initialized `usize` values.
    slots.map(|slot| unsafe { slot.assume_init() })
}

// =========================================================================
// 3. Bounds-checked raw pointer read (no DANGLING POINTER or OOB read)
// =========================================================================

fn checked_offset_read_sound(data: &[i32], index: usize) -> Option<i32> {
    if index >= data.len() {
        return None;
    }

    let ptr: *const i32 = data.as_ptr();

    // SAFETY: `index < data.len()` was just checked, so `ptr.add(index)` points
    // to a live, aligned, initialized `i32` inside `data`'s allocation.
    Some(unsafe { *ptr.add(index) })
}

// =========================================================================
// 4. Opt-in deliberately broken variant (`--features ub-demo`)
// =========================================================================
//
// This function compiles cleanly under `rustc` and Clippy with zero warnings --
// and might even print `20` on a normal run! Yet it violates Rust's ALIASING
// rules (STACKED BORROWS):
//
//   1. `p1` is derived from `&mut value`.
//   2. Creating a second mutable borrow `r2 = &mut value` asserts exclusive
//      access to `value`, which pops `p1`'s write permission off the borrow
//      stack.
//   3. Writing through `p1` *after* `r2` was used is immediate UNDEFINED
//      BEHAVIOR, which Miri catches on the exact line.
//
// It is compiled ONLY when the learner explicitly enables `--features ub-demo`.

#[cfg(feature = "ub-demo")]
fn aliasing_ub_broken() -> i32 {
    let mut value = 10_i32;

    // Derive a raw pointer from an exclusive reference to `value`.
    let p1: *mut i32 = &mut value;

    // Taking a fresh `&mut value` asserts exclusive access and invalidates `p1`
    // under Stacked Borrows!
    let r2: &mut i32 = &mut value;
    *r2 = 20;

    // SAFETY: INTENTIONALLY VIOLATED FOR `--features ub-demo`! `p1` was
    // invalidated when `r2` reborrowed `value` exclusively. Miri reports
    // Undefined Behavior here. Never write this in real code.
    unsafe {
        *p1 = 30;
    }

    value
}

fn main() {
    let mut nums = [10, 20, 30, 40];
    let swapped = swap_sound(&mut nums, 1, 3);
    assert!(swapped);
    println!("Sound pointer swap: {nums:?}");

    let squares: [usize; 5] = init_squares_sound();
    println!("Sound MaybeUninit squares: {squares:?}");

    let ok = checked_offset_read_sound(&nums, 2);
    let oob = checked_offset_read_sound(&nums, 10);
    println!("Sound checked read: {ok:?}, out-of-bounds: {oob:?}");

    println!(
        "Miri ub-demo feature enabled: {}",
        cfg!(feature = "ub-demo")
    );

    #[cfg(feature = "ub-demo")]
    {
        let broken = aliasing_ub_broken();
        println!("ub-demo returned: {broken}");
    }
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. UNDEFINED BEHAVIOR invalidates the compiler's assumptions -- passing
//    ordinary `cargo test` does NOT prove `unsafe` code is sound.
// 2. Miri (`cargo +nightly-2026-12-06 miri test`) interprets MIR dynamically
//    and catches ALIASING (STACKED BORROWS), DANGLING POINTERS, uninitialized
//    reads, and out-of-bounds accesses.
// 3. Use `MaybeUninit<T>` whenever initializing memory incrementally, and only
//    call `assume_init()` once every byte is provably written.
// 4. Derive cooperating raw pointers from a single base pointer (`as_mut_ptr`)
//    rather than weaving raw pointers around fresh `&mut` references.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_sound_handles_distinct_same_and_oob() {
        let mut items = [10, 20, 30, 40];
        assert!(swap_sound(&mut items, 1, 3));
        assert_eq!(items, [10, 40, 30, 20]);
        assert!(swap_sound(&mut items, 2, 2));
        assert_eq!(items, [10, 40, 30, 20]);
        assert!(!swap_sound(&mut items, 0, 4));
        assert!(!swap_sound(&mut items, 9, 1));
    }

    #[test]
    fn init_squares_sound_initializes_every_slot() {
        let s5: [usize; 5] = init_squares_sound();
        assert_eq!(s5, [0, 1, 4, 9, 16]);
        let s0: [usize; 0] = init_squares_sound();
        assert_eq!(s0, []);
    }

    #[test]
    fn checked_offset_read_sound_guards_bounds() {
        let data = [5, 10, 15];
        assert_eq!(checked_offset_read_sound(&data, 0), Some(5));
        assert_eq!(checked_offset_read_sound(&data, 2), Some(15));
        assert_eq!(checked_offset_read_sound(&data, 3), None);
        assert_eq!(checked_offset_read_sound(&[], 0), None);
    }

    #[cfg(feature = "ub-demo")]
    #[test]
    fn miri_catches_aliasing_ub_demo() {
        // Under normal `cargo test --features ub-demo` this appears to pass,
        // demonstrating why tests alone cannot prove soundness.
        // Under `cargo +nightly-2026-12-06 miri test -p l62-miri-and-undefined-behavior --features ub-demo`,
        // Miri immediately aborts with an Undefined Behavior aliasing error!
        assert_eq!(aliasing_ub_broken(), 30);
    }
}
