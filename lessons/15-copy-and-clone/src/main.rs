//! # Lesson 15: Copy and Clone
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Why stack-only `Copy` types duplicate implicitly on assignment while
//! heap-owning types like `String` move, what `.clone()` allocates on the
//! heap, when cloning is the right choice vs borrowing, and why moving a
//! borrowed value fails with `E0505`.
//!
//! Run it with: `cargo run -p l15-copy-and-clone`

// --- LESSON START ---

// --- Part 1: Implicit `Copy` on the Stack ---
//
// In Lesson 11, assigning `let second = first;` on a `String` MOVED ownership
// and invalidated `first`, yet `let b = a;` on an `i32` left BOTH `a` and `b`
// valid. Why the difference?
//
// Types that live entirely on the stack and require no special cleanup are
// COPY types:
//   - all integers (`i32`, `u8`, `usize`, ...), floats (`f64`, `f32`), `bool`, `char`
//   - shared references (`&T` and `&str`) -- copying a pointer does not duplicate data
//   - tuples and arrays whose elements are ALL `Copy` (such as `(i32, bool)` or `[i32; 3]`)
//
// A tuple like `(i32, String)` is NOT `Copy`, because `String` owns heap memory.
//
//   BEFORE `let mut b = a;` (`i32` is `Copy`):
//   STACK
//   +---------------+
//   | a: i32 = 42   |
//   +---------------+
//
//   AFTER `let mut b = a; b += 8;` (cheap bitwise stack copy -- zero heap work!):
//   STACK
//   +---------------+
//   | a: i32 = 42   |   <-- still valid and unchanged
//   | b: i32 = 50   |   <-- independent stack copy
//   +---------------+
fn add_copied_offset(pair: (i32, bool), delta: i32) -> (i32, bool) {
    (pair.0 + delta, pair.1)
}

// --- Part 2: Explicit `Clone` (Deep Copy on the Heap) ---
//
// To duplicate a `String` so BOTH variables own independent text, call
// `.clone()`. A CLONE performs a DEEP COPY: it allocates a brand-new heap
// buffer and copies every byte into it.
//
//   BEFORE `let mut edited = original.clone();`:
//   STACK                                  HEAP
//   +----------------------+               +---+---+---+---+---+---+---+---+
//   | original: String     |               | d | r | a | f | t |   | v | 1 |
//   |   ptr  --------------+-------------->|   |   |   |   |   |   |   |   |
//   |   len = 8, cap = 8   |               +---+---+---+---+---+---+---+---+
//   +----------------------+
//
//   AFTER `let mut edited = original.clone(); edited.push_str(" [final]");`:
//   STACK                                  HEAP (TWO independent allocations!)
//   +----------------------+               +---+---+---+---+---+---+---+---+
//   | original: String     |               | d | r | a | f | t |   | v | 1 |
//   |   ptr  --------------+-------------->|   |   |   |   |   |   |   |   |
//   |   len = 8, cap = 8   |               +---+---+---+---+---+---+---+---+
//   +----------------------+
//   | edited: String       |               +---+---+---+---+---+---+---+---+---+...
//   |   ptr  --------------+-------------->| d | r | a | f | t |   | v | 1 |   |...
//   |   len = 16, cap >=16 |               +---+---+---+---+---+---+---+---+---+...
//   +----------------------+
//
// Rust makes `.clone()` explicit so expensive heap allocations never happen by
// accident in hidden places -- you can always see them right in the code.

// --- Part 3: When Cloning Is the Right Answer (and When Borrowing Wins) ---
//
// Prefer borrowing (`&str`, `&[T]`) whenever a function only needs to READ.
// Call `.clone()` when:
//   1. You genuinely need TWO independent owned values that will diverge
//      (for example, preserving `original` while editing `edited`).
//   2. A function you must call takes ownership (`String`), and you still need
//      to keep your own copy or an active borrow alive (otherwise moving a
//      borrowed value fails with `E0505`).
fn fork_with_tag(original: &str, tag: &str) -> (String, String) {
    let base = String::from(original);
    let mut edited = base.clone();
    edited.push_str(tag);
    (base, edited)
}

fn consume_owned(text: String) -> usize {
    text.len()
}

fn main() {
    // 1. Copy on primitives, tuples, and arrays:
    let a = 42;
    let mut b = a;
    b += 8;
    let pair = (3, true);
    let shifted = add_copied_offset(pair, 7);
    println!(
        "Copy values stay independent: a = {a}, b = {b}; pair = ({}, {})",
        pair.0, pair.1
    );
    println!("Shifted copy of pair: ({}, {})", shifted.0, shifted.1);

    let orig_arr = [10, 20, 30];
    let mut edited_arr = orig_arr;
    edited_arr[0] = 99;
    println!(
        "Copied array stays untouched: orig[0] = {}, edited[0] = {}",
        orig_arr[0], edited_arr[0]
    );

    // 2. Explicit `.clone()` creates two independent heap allocations:
    let (original, edited) = fork_with_tag("draft v1", " [final]");
    let same_heap_buffer = original.as_ptr() == edited.as_ptr();
    println!("Cloned strings have separate heap buffers (same pointer? {same_heap_buffer})");
    println!("Original: '{original}', edited clone: '{edited}'");

    // 3. Cloning lets a consuming function take ownership while our borrow stays valid:
    let view: &str = &original;
    let consumed_len = consume_owned(original.clone());
    println!("Consumed clone length: {consumed_len}, original still alive: '{view}'");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - `Copy` types (numbers, `bool`, `char`, `&T`, and tuples/arrays of `Copy`
//   types) duplicate automatically on the stack with zero heap allocation.
// - Heap-owning types like `String` move instead of copying; call `.clone()`
//   to perform an explicit deep copy into a separate heap allocation.
// - Borrow with `&str` or `&[T]` for read-only work; use `.clone()` when you
//   truly need two independent owned copies or must feed an owning API while
//   keeping the original alive.
// - Trying to move a value while a reference to it is still active fails at
//   compile time with `E0505`.

// Automated tests (`cargo test -p l15-copy-and-clone`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{add_copied_offset, consume_owned, fork_with_tag};

    #[test]
    fn copy_types_remain_usable_after_assignment_and_calls() {
        let pair = (3, true);
        let shifted = add_copied_offset(pair, 7);
        assert_eq!(pair, (3, true));
        assert_eq!(shifted, (10, true));

        let orig = [10, 20, 30];
        let mut copy = orig;
        copy[0] = 99;
        assert_eq!(orig, [10, 20, 30]);
        assert_eq!(copy, [99, 20, 30]);
    }

    #[test]
    fn clone_allocates_an_independent_heap_buffer() {
        let (original, edited) = fork_with_tag("draft v1", " [final]");
        assert_eq!(original, "draft v1");
        assert_eq!(edited, "draft v1 [final]");
        assert_ne!(original.as_ptr(), edited.as_ptr());
    }

    #[test]
    fn cloning_for_consumer_preserves_borrow_of_original() {
        let original = String::from("draft v1");
        let view = &original[..5];
        let len = consume_owned(original.clone());
        assert_eq!(len, 8);
        assert_eq!(view, "draft");
    }
}
