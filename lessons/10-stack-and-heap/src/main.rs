//! # Lesson 10: Stack and Heap
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Seeing how memory is organized while a Rust program runs: fixed-size values
//! on the stack, growable data on the heap, why `String` keeps a small 3-word
//! header on the stack pointing to bytes on the heap, and how capacity and
//! reallocation work.
//!
//! Run it with: `cargo run -p l10-stack-and-heap`

// --- LESSON START ---

use std::mem::size_of;

// --- Part 1: The Stack ---
//
// When your program runs, it uses two main regions of memory: the STACK and
// the HEAP.
//
// The STACK works like a neat stack of plates (last-in, first-out). Every time
// a function is called, Rust pushes a STACK FRAME holding that function's
// fixed-size parameters and local variables (`i32`, `bool`, `char`, tuples,
// fixed-size arrays). When the function returns, its entire frame is popped in
// one instant step.
//
//   BEFORE calling add_bonus(10):         DURING add_bonus(10):               AFTER add_bonus returns:
//   +---------------------------+         +---------------------------+       +---------------------------+
//   | main() frame              |         | add_bonus() frame         |       | main() frame              |
//   |   score: i32 = 10         |         |   base: i32 = 10          |       |   score: i32 = 10         |
//   |   ready: bool = true      |         |   bonus: i32 = 5          |       |   ready: bool = true      |
//   +---------------------------+         +---------------------------+       |   total: i32 = 15         |
//                                         | main() frame              |       +---------------------------+
//                                         |   score: i32 = 10         |       (add_bonus frame popped!)
//                                         |   ready: bool = true      |
//                                         +---------------------------+
fn add_bonus(base: i32) -> i32 {
    let bonus: i32 = 5;
    base + bonus
}

// --- Part 2: The Heap and How `String` Bridges Both ---
//
// The stack is blazing fast, but everything stored directly on it must have a
// fixed size known at compile time. User input or text built in a loop can
// grow to any length at runtime, so its bytes cannot live directly on the
// stack. Instead, `String` requests a block of memory on the HEAP -- an
// ALLOCATION -- and keeps a small 3-word header on the stack:
//
//   1. `ptr` -- a POINTER (memory address) to the first byte on the heap.
//   2. `len` -- how many bytes are currently used (`s.len()`).
//   3. `cap` -- the CAPACITY, or how many bytes fit before a larger heap
//      buffer must be allocated (`s.capacity()`, always `>= len`).
//
//   BEFORE s.push_str(" world"):
//   STACK (frame)                          HEAP
//   +--------------------+                 +---+---+---+---+---+
//   | s: String          |                 | h | e | l | l | o |
//   |   ptr  ------------+---------------->|   |   |   |   |   |
//   |   len  = 5         |                 +---+---+---+---+---+
//   |   cap  = 5         |                   5 bytes allocated
//   +--------------------+
//
//   AFTER s.push_str(" world") (exceeds cap = 5 -> allocates larger buffer):
//   STACK (frame)                          HEAP (new buffer; old buffer freed)
//   +--------------------+                 +---+---+---+---+---+---+---+---+---+---+---+---+
//   | s: String          |                 | h | e | l | l | o |   | w | o | r | l | d |...|
//   |   ptr  ------------+---------------->|   |   |   |   |   |   |   |   |   |   |   |   |
//   |   len  = 11        |                 +---+---+---+---+---+---+---+---+---+---+---+---+
//   |   cap >= 11        |                   at least 11 bytes allocated
//   +--------------------+
//
// Notice that the stack header of `String` NEVER changes size -- whether the
// string holds 0 bytes or 1,000,000 bytes, its stack footprint is always 3
// pointer-sized words (`ptr`, `len`, `cap`).
fn string_header_word_count() -> usize {
    // `size_of::<T>()` (using turbofish from Lesson 6) reports the stack size
    // of type `T` in bytes.
    size_of::<String>() / size_of::<usize>()
}

// An empty `String::new()` does not even allocate on the heap yet: its
// capacity is 0 until you push at least one byte.
fn empty_string_allocates() -> bool {
    let empty = String::new();
    empty.capacity() > 0
}

// Grows a `String` from `base` by appending `suffix` and reports
// `(before_len, before_cap, after_len, after_cap)`.
fn grow_and_measure(base: &str, suffix: &str) -> (usize, usize, usize, usize) {
    let mut text = String::from(base);
    let before_len = text.len();
    let before_cap = text.capacity();

    text.push_str(suffix);
    let after_len = text.len();
    let after_cap = text.capacity();

    (before_len, before_cap, after_len, after_cap)
}

// --- Part 3: Avoiding Extra Allocations with `with_capacity` ---
//
// When you know roughly how many bytes a `String` will need,
// `String::with_capacity(n)` reserves a heap buffer big enough up front so
// repeated `.push_str()` calls fill the existing buffer without reallocating.
//
//   BEFORE loop (String::with_capacity(10)):
//   STACK                                  HEAP (10 empty slots ready)
//   +--------------------+                 +---+---+---+---+---+---+---+---+---+---+
//   | buf: String        |                 | . | . | . | . | . | . | . | . | . | . |
//   |   ptr  ------------+---------------->|   |   |   |   |   |   |   |   |   |   |
//   |   len  = 0         |                 +---+---+---+---+---+---+---+---+---+---+
//   |   cap >= 10        |
//   +--------------------+
//
//   AFTER 5 calls to buf.push_str("ha"):
//   STACK                                  HEAP (same buffer, no reallocation!)
//   +--------------------+                 +---+---+---+---+---+---+---+---+---+---+
//   | buf: String        |                 | h | a | h | a | h | a | h | a | h | a |
//   |   ptr  ------------+---------------->|   |   |   |   |   |   |   |   |   |   |
//   |   len  = 10        |                 +---+---+---+---+---+---+---+---+---+---+
//   |   cap >= 10        |
//   +--------------------+
fn repeat_preallocated(piece: &str, count: usize) -> (String, bool) {
    let mut buf = String::with_capacity(piece.len() * count);
    let initial_cap = buf.capacity();

    for _ in 0..count {
        buf.push_str(piece);
    }

    let reallocated = buf.capacity() != initial_cap;
    (buf, reallocated)
}

fn main() {
    let score: i32 = 10;
    let total = add_bonus(score);
    println!("Stack value after add_bonus({score}): {total}");

    let empty = String::new();
    println!(
        "Empty String: len = {}, capacity = {} (allocated? {})",
        empty.len(),
        empty.capacity(),
        empty_string_allocates()
    );

    println!(
        "String stack header size: {} pointer-sized words ({} bytes on this machine)",
        string_header_word_count(),
        size_of::<String>()
    );
    println!(
        "Fixed-size stack types: i32 = {} bytes, [i32; 4] = {} bytes",
        size_of::<i32>(),
        size_of::<[i32; 4]>()
    );

    let (before_len, before_cap, after_len, after_cap) = grow_and_measure("hello", " world");
    println!("Before push_str: len = {before_len}, capacity = {before_cap}");
    println!(
        "After push_str: len = {after_len}, capacity >= len? {}",
        after_cap >= after_len
    );

    let (repeated, reallocated) = repeat_preallocated("ha", 5);
    println!(
        "Preallocated 'ha' x 5: len = {}, reallocated? {reallocated} ({repeated})",
        repeated.len()
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - The stack stores fixed-size local variables in LIFO stack frames that are
//   pushed on function call and popped on return.
// - The heap stores dynamically sized data (such as a `String`'s UTF-8 bytes)
//   whose length can grow at runtime.
// - A `String` keeps a fixed 3-word header on the stack (`ptr`, `len`, `cap`)
//   pointing to its bytes on the heap.
// - `String::new()` has capacity 0 and performs no heap allocation until text
//   is pushed; `String::with_capacity(n)` reserves space up front to avoid
//   reallocations.
// - Understanding this stack-header + heap-buffer split is the key to
//   ownership and moves in Lesson 11.

// Automated tests (`cargo test -p l10-stack-and-heap`): `#[test]` marks each
// test function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{
        add_bonus, empty_string_allocates, grow_and_measure, repeat_preallocated,
        string_header_word_count,
    };

    #[test]
    fn stack_function_returns_sum() {
        assert_eq!(add_bonus(10), 15);
        assert_eq!(add_bonus(-5), 0);
    }

    #[test]
    fn string_header_is_always_three_words_and_empty_does_not_allocate() {
        assert_eq!(string_header_word_count(), 3);
        assert!(!empty_string_allocates());
    }

    #[test]
    fn growing_string_increases_len_and_keeps_capacity_sufficient() {
        let (before_len, before_cap, after_len, after_cap) = grow_and_measure("hello", " world");
        assert_eq!(before_len, 5);
        assert!(before_cap >= 5);
        assert_eq!(after_len, 11);
        assert!(after_cap >= after_len);
    }

    #[test]
    fn preallocated_string_builds_without_reallocation() {
        let (built, reallocated) = repeat_preallocated("ha", 5);
        assert_eq!(built, "hahahahaha");
        assert!(!reallocated);
    }
}
