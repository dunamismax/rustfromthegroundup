//! # Lesson 54: Unsafe Rust
//!
//! Part 7: Under the Hood. First published 2026-12-09.
//!
//! Learns what `unsafe` Rust allows (and what it does not turn off), how raw
//! pointers work, why every `unsafe` block must document its safety invariant,
//! and how to wrap `unsafe` operations inside a sound, safe API verified by
//! Miri.
//!
//! Run it with: `cargo run -p l54-unsafe-rust`

use std::ptr;
use std::slice;

// --- LESSON START ---

// Everything you have written in Lessons 1 through 53 has been safe Rust, where
// the compiler statically prevents memory corruption and data races.
//
// Sometimes, though, the compiler's conservative analysis cannot prove that a
// low-level operation is valid -- or you need to talk directly to C libraries
// or operating-system hardware. UNSAFE RUST is a small opt-in subset of the
// language that unlocks exactly five extra operations:
//
//   1. Dereferencing a RAW POINTER (`*const T` or `*mut T`).
//   2. Calling an `unsafe fn` (including foreign C functions in Lesson 55).
//   3. Reading or writing a `static mut` variable.
//   4. Implementing an `unsafe trait` (such as `Send` or `Sync`).
//   5. Accessing fields of a `union`.
//
// Crucially, `unsafe { ... }` does NOT turn off the borrow checker, type
// checker, or slice bounds checks. It simply tells the compiler: "For these
// specific low-level operations, I have manually verified the SAFETY INVARIANT
// that guarantees no UNDEFINED BEHAVIOR can occur."
//
// A safe function that uses `unsafe` internally is called SOUND if no possible
// sequence of safe calls can ever trigger undefined behavior. Keep `unsafe`
// blocks as tiny as possible, state the invariant in a `// SAFETY:` comment
// directly above every `unsafe` block, and test them with MIRI (covered in
// depth in Lesson 62).

/// Demonstrates creating raw pointers safely and dereferencing them inside
/// small `unsafe` blocks with explicit `// SAFETY:` invariants.
fn raw_pointer_round_trip(initial: i32, updated: i32) -> (i32, i32) {
    let mut value = initial;

    // Creating a RAW POINTER is completely safe! Rust 2024 provides `&raw const`
    // and `&raw mut` so you can form raw pointers without even creating an
    // intermediate reference. Only *dereferencing* a raw pointer requires
    // `unsafe` (trying without `unsafe` fails with `E0133`).
    let read_ptr: *const i32 = &raw const value;

    // SAFETY: `read_ptr` was just created from the live, aligned stack variable
    // `value`, which has not been moved or dropped.
    let before = unsafe { *read_ptr };

    // Form a mutable raw pointer when we are ready to write. Notice we stop
    // using `read_ptr` before writing through `write_ptr` so we respect Rust's
    // aliasing rules (Miri checks these dynamically!).
    let write_ptr: *mut i32 = &raw mut value;

    // SAFETY: `write_ptr` points to the live, aligned, initialized `value` on
    // our stack frame, and no other pointer or reference aliases it during this
    // write.
    unsafe {
        *write_ptr = updated;
    }

    let after_ptr: *const i32 = &raw const value;

    // SAFETY: `after_ptr` points to the live, aligned, initialized `value`
    // after the write above completed.
    let after = unsafe { *after_ptr };
    (before, after)
}

/// Splits a mutable slice into two non-overlapping mutable sub-slices at `mid`.
///
/// Safe Rust's borrow checker cannot prove that `&mut values[..mid]` and
/// `&mut values[mid..]` do not overlap -- it only sees two mutable borrows of
/// `values`. This function enforces the SAFETY INVARIANT (`mid <= len`) up
/// front so the public API is completely SOUND for every possible caller.
///
/// # Panics
///
/// Panics if `mid > values.len()`, matching `slice::split_at_mut`.
fn split_at_mut_custom<T>(values: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = values.len();

    // Check the invariant BEFORE entering `unsafe`. If a caller passes an
    // out-of-bounds index, we panic cleanly instead of causing undefined
    // behavior.
    assert!(
        mid <= len,
        "split index {mid} out of bounds for slice of length {len}"
    );

    let ptr: *mut T = values.as_mut_ptr();

    // SAFETY:
    // - `ptr` comes from a valid mutable slice `&mut [T]`, so it is non-null,
    //   properly aligned for `T`, and valid for reads and writes across `len`
    //   contiguous initialized elements.
    // - `assert!(mid <= len)` guarantees both `0..mid` and `mid..len` lie
    //   within the original allocation and do not overlap.
    // - `ptr.add(mid)` stays within (or one-past-the-end of) the same allocated
    //   object, and `len - mid` cannot underflow.
    // - The returned slices borrow `values` exclusively for the input lifetime,
    //   so no other alias to `values` can exist while either half is live.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

/// Swaps two elements of a slice using raw pointers, returning `false` if
/// either index is out of bounds.
fn swap_indices<T>(values: &mut [T], a: usize, b: usize) -> bool {
    if a >= values.len() || b >= values.len() {
        return false;
    }

    let base: *mut T = values.as_mut_ptr();

    // SAFETY:
    // - Both `a < values.len()` and `b < values.len()` were checked above, so
    //   `base.add(a)` and `base.add(b)` both point to valid, aligned,
    //   initialized `T` values within the same slice allocation.
    // - `std::ptr::swap` explicitly permits overlapping pointers (so `a == b`
    //   is completely sound and becomes a no-op).
    unsafe {
        ptr::swap(base.add(a), base.add(b));
    }
    true
}

/// Reads an element without a bounds check.
///
/// Marking a function `unsafe fn` tells callers that it has preconditions the
/// compiler cannot check. Every `unsafe fn` should document its contract in a
/// `# Safety` section.
///
/// # Safety
///
/// The caller must guarantee that `index < slice.len()`.
unsafe fn read_unchecked(slice: &[i32], index: usize) -> i32 {
    let ptr: *const i32 = slice.as_ptr();

    // In Rust 2024 (`unsafe_op_in_unsafe_fn`), even inside an `unsafe fn` you
    // still wrap the actual unsafe operation in an explicit `unsafe` block with
    // a `// SAFETY:` comment explaining how the caller's contract discharges it.
    //
    // SAFETY: The caller guarantees `index < slice.len()`, so `ptr.add(index)`
    // is in bounds, aligned, and points to an initialized `i32`.
    unsafe { *ptr.add(index) }
}

/// Safe wrapper around `read_unchecked`: checks the precondition and returns
/// `None` instead of allowing undefined behavior on out-of-bounds indices.
fn checked_read(slice: &[i32], index: usize) -> Option<i32> {
    if index < slice.len() {
        // SAFETY: We just verified `index < slice.len()`, satisfying
        // `read_unchecked`'s safety contract.
        Some(unsafe { read_unchecked(slice, index) })
    } else {
        None
    }
}

fn main() {
    let (before, after) = raw_pointer_round_trip(10, 25);
    println!("Raw pointer read/write: before = {before}, after = {after}");

    let mut data = [1, 2, 3, 4, 5];
    let (left, right) = split_at_mut_custom(&mut data, 2);
    println!("Custom split_at_mut: left = {left:?}, right = {right:?}");

    let mut nums = [10, 20, 30, 40, 50];
    let swapped = swap_indices(&mut nums, 1, 4);
    assert!(swapped);
    println!("Swapped indices (1, 4): {nums:?}");

    let ok = checked_read(&nums, 2);
    let oob = checked_read(&nums, 9);
    println!("Checked unsafe read: index 2 = {ok:?}, index 9 = {oob:?}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// 1. `unsafe` unlocks exactly five operations (raw pointer dereference, calling
//    `unsafe fn`, `static mut`, implementing `unsafe trait`, union fields). It
//    never disables the borrow checker or type checker on safe code.
// 2. Creating raw pointers with `&raw const` / `&raw mut` is safe; only
//    dereferencing them requires `unsafe` (`E0133` otherwise).
// 3. Always keep `unsafe` blocks tiny, document the exact safety invariant in a
//    `// SAFETY:` comment, and encapsulate them behind a sound safe API.
// 4. Mark functions with unchecked preconditions `unsafe fn` and document the
//    caller's responsibilities under `# Safety`.
// 5. Run Miri (`cargo +nightly miri test`) on unsafe code to catch aliasing,
//    dangling-pointer, and out-of-bounds undefined behavior automatically.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_pointer_updates_value_in_place() {
        assert_eq!(raw_pointer_round_trip(10, 25), (10, 25));
        assert_eq!(raw_pointer_round_trip(-3, 99), (-3, 99));
    }

    #[test]
    fn split_at_mut_handles_middle_edges_and_empty() {
        let mut items = [1, 2, 3, 4, 5];
        let (left, right) = split_at_mut_custom(&mut items, 2);
        left[0] = 10;
        right[2] = 50;
        assert_eq!(items, [10, 2, 3, 4, 50]);

        let (empty_l, all_r) = split_at_mut_custom(&mut items, 0);
        assert!(empty_l.is_empty());
        assert_eq!(all_r.len(), 5);

        let (all_l, empty_r) = split_at_mut_custom(&mut items, 5);
        assert_eq!(all_l.len(), 5);
        assert!(empty_r.is_empty());

        let mut empty: [i32; 0] = [];
        let (a, b) = split_at_mut_custom(&mut empty, 0);
        assert!(a.is_empty() && b.is_empty());
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn split_at_mut_panics_when_mid_exceeds_len() {
        let mut items = [1, 2, 3];
        let _ = split_at_mut_custom(&mut items, 4);
    }

    #[test]
    fn swap_indices_handles_valid_same_and_out_of_bounds() {
        let mut values = ["alpha", "beta", "gamma"];
        assert!(swap_indices(&mut values, 0, 2));
        assert_eq!(values, ["gamma", "beta", "alpha"]);

        // Swapping an index with itself must be sound (overlapping pointers).
        assert!(swap_indices(&mut values, 1, 1));
        assert_eq!(values, ["gamma", "beta", "alpha"]);

        // Out-of-bounds indices return false without mutating or UB.
        assert!(!swap_indices(&mut values, 0, 3));
        assert!(!swap_indices(&mut values, 9, 1));
        assert_eq!(values, ["gamma", "beta", "alpha"]);
    }

    #[test]
    fn checked_read_enforces_bounds_before_unsafe_call() {
        let data = [7, 14, 21];
        assert_eq!(checked_read(&data, 0), Some(7));
        assert_eq!(checked_read(&data, 2), Some(21));
        assert_eq!(checked_read(&data, 3), None);
        assert_eq!(checked_read(&[], 0), None);
    }
}
