//! # Lesson 12: Borrowing
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Lending values temporarily with shared references (`&T`), passing
//! references into functions so callers keep ownership, having multiple
//! simultaneous readers, why read-only text functions take `&str` instead of
//! `&String`, and why mutating through a shared reference fails with `E0596`.
//!
//! Run it with: `cargo run -p l12-borrowing`

// --- LESSON START ---

// --- Part 1: Borrowing Instead of Moving ---
//
// In Lesson 11, calling `measure_and_return(text)` had to return a tuple
// `(String, usize)` just so the caller would not lose ownership of its own
// `String`. That gets noisy fast.
//
// Instead, you can create a REFERENCE using `&`. Creating a reference is
// called BORROWING: the borrower can read the value temporarily, while the
// original variable remains the sole owner. Because a reference does NOT own
// the value, nothing is freed when the reference goes out of scope.
//
//   BEFORE calling `byte_len(&title)`:
//   STACK (main frame)                     HEAP
//   +--------------------+                 +---+---+---+---+---+
//   | title: String      |                 | H | e | l | l | o |
//   |   ptr  ------------+---------------->|   |   |   |   |   |
//   |   len = 5, cap = 5 |                 +---+---+---+---+---+
//   +--------------------+
//
//   DURING `byte_len(text: &str)` (borrows without moving):
//   STACK                                  HEAP (untouched; still owned by `title`)
//   +--------------------+
//   | byte_len() frame   |
//   |   text: &str ------+-----------------+
//   +--------------------+                 v
//   | main() frame       |                 +---+---+---+---+---+
//   |   title: String    |                 | H | e | l | l | o |
//   |     ptr -----------+---------------->|   |   |   |   |   |
//   |     len=5, cap=5   |                 +---+---+---+---+---+
//   +--------------------+
//
//   AFTER `byte_len` returns:
//   STACK (main frame)                     HEAP (NOT freed! `title` still owns it)
//   +--------------------+                 +---+---+---+---+---+
//   | title: String      |                 | H | e | l | l | o |
//   |   ptr  ------------+---------------->|   |   |   |   |   |
//   |   len = 5, cap = 5 |                 +---+---+---+---+---+
//   +--------------------+
fn byte_len(text: &str) -> usize {
    text.len()
}

// --- Part 2: Why `&str` Parameters Beat `&String` ---
//
// Whenever a function only needs to READ text, write `text: &str` instead of
// `text: &String`:
//
//   `&String` (two hops: reference -> String header -> heap bytes):
//     r: &String ---> [ ptr | len | cap ] ---> [ H | e | l | l | o ]
//
//   `&str` (one direct view: ptr + len right at the bytes):
//     s: &str [ ptr | len ] -----------------> [ H | e | l | l | o ]
//
// Rust automatically turns `&String` into `&str` when you pass `&my_string` to
// a `&str` parameter, AND the exact same function also accepts string literals
// like `"one two three"` without allocating a `String`!
fn count_words(text: &str) -> usize {
    let mut words: usize = 0;
    let mut in_word = false;

    for ch in text.chars() {
        if ch.is_whitespace() {
            in_word = false;
        } else if !in_word {
            words += 1;
            in_word = true;
        }
    }

    words
}

// --- Part 3: Borrowing Any Value (`&T`) and Many Simultaneous Readers ---
//
// Borrowing works for any type, not just strings. Passing `&[i32; 5]` borrows
// a fixed-size array by reference instead of copying every element onto the
// callee's stack frame.
fn sum_borrowed(values: &[i32; 5]) -> i32 {
    let mut total = 0;
    for value in values {
        // Here `value` has type `&i32`; `*value` reads the `i32` it points to
        // (and `+=` also works directly with `&i32`).
        total += *value;
    }
    total
}

// Every `&T` is a SHARED REFERENCE (read-only by default):
// - You can have as many shared references (`r1`, `r2`, ...) active at the same
//   time as you like, because none of them can change the data underneath.
// - Trying to mutate through a `&T` fails at compile time with error `E0596`.
//   (Lesson 13 teaches mutable references `&mut T` for controlled edits.)
//
//   STACK                                  HEAP
//   +--------------------+
//   | r1: &String -------+--+
//   | r2: &String -------+--+              +---+---+---+---+---+---+
//   | title: String <----+--+              | H | e | l | l | o | ! |
//   |   ptr  ------------+---------------->|   |   |   |   |   |   |
//   +--------------------+                 +---+---+---+---+---+---+
//   (Both `r1` and `r2` read safely at the same time.)
fn combine_borrowed_labels(left: &str, right: &str) -> String {
    format!("{left} / {right}")
}

fn main() {
    let title = String::from("Hello, Rust!");

    // Pass `&title` multiple times -- `title` is never moved!
    let bytes = byte_len(&title);
    let words = count_words(&title);
    println!("Owner still holds '{title}' ({bytes} bytes, {words} words)");

    // Multiple shared references to the same owner at the same time:
    let reader_a: &String = &title;
    let reader_b: &String = &title;
    println!("Two shared readers see: '{reader_a}' and '{reader_b}'");

    // Because `count_words` takes `&str`, string literals work directly too:
    let literal_words = count_words("borrow without moving");
    println!("Literal '&str' also works: {literal_words} words");

    // Borrowing an array with `&`:
    let scores: [i32; 5] = [10, 20, 30, 40, 50];
    let sum = sum_borrowed(&scores);
    println!("Sum of borrowed array: {sum}");

    let combined = combine_borrowed_labels(&title, "Part 2");
    println!("Combined labels: {combined}");
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - Borrowing (`&value`) creates a reference that lets code read a value
//   without taking ownership; nothing is freed when a reference ends.
// - Shared references (`&T`) are read-only; attempting to mutate through `&T`
//   fails at compile time with `E0596`.
// - You can hold any number of shared references to the same value at once.
// - Prefer `&str` over `&String` for read-only text parameters so callers can
//   pass both `&String` values and string literals directly.

// Automated tests (`cargo test -p l12-borrowing`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{byte_len, combine_borrowed_labels, count_words, sum_borrowed};

    #[test]
    fn borrows_string_repeatedly_without_moving() {
        let title = String::from("Hello, Rust!");
        assert_eq!(byte_len(&title), 12);
        assert_eq!(count_words(&title), 2);
        // `title` is still owned here and usable after both borrows.
        assert_eq!(title, "Hello, Rust!");
    }

    #[test]
    fn str_parameter_accepts_both_string_ref_and_literal() {
        let owned = String::from("  one   two\tthree\n");
        assert_eq!(count_words(&owned), 3);
        assert_eq!(count_words("single"), 1);
        assert_eq!(count_words("   "), 0);
        assert_eq!(
            combine_borrowed_labels(owned.trim(), "ok"),
            "one   two\tthree / ok"
        );
    }

    #[test]
    fn borrows_fixed_size_array_for_summing() {
        let nums = [10, 20, 30, 40, 50];
        assert_eq!(sum_borrowed(&nums), 150);
        assert_eq!(nums[0], 10);
    }
}
