//! # Lesson 14: Slices
//!
//! Part 2: Ownership. First published 2026-12-09.
//!
//! Borrowing a contiguous portion of a `String` or an array with string slices
//! (`&str`) and array slices (`&[T]`, `&mut [T]`), slicing with ranges,
//! returning a slice tied to its input, and why mutating a `String` while a
//! slice of it is still alive fails with `E0502`.
//!
//! Run it with: `cargo run -p l14-slices`

// --- LESSON START ---

// --- Part 1: What a Slice Is (and Why It Allocates Nothing) ---
//
// A SLICE is a borrowed, non-owning view into a contiguous range of elements
// inside a `String` or an array.
//
// Under the hood, a slice (`&str` or `&[T]`) is a FAT POINTER -- two words on
// the stack:
//   1. `ptr`: the address of the FIRST byte/element in the slice.
//   2. `len`: how many bytes/elements the slice covers.
//
//   BEFORE slicing `let sentence = String::from("Rust is fast");`:
//   STACK                                  HEAP
//   +----------------------+               +---+---+---+---+---+---+---+---+---+---+---+---+
//   | sentence: String     |               | R | u | s | t |   | i | s |   | f | a | s | t |
//   |   ptr  --------------+-------------->| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |10 |11 |
//   |   len = 12, cap = 12 |               +---+---+---+---+---+---+---+---+---+---+---+---+
//   +----------------------+
//
//   AFTER `let first = &sentence[..4]; let rest = &sentence[5..];`:
//   STACK                                  HEAP (zero bytes copied!)
//   +----------------------+               +---+---+---+---+---+---+---+---+---+---+---+---+
//   | sentence: String     |               | R | u | s | t |   | i | s |   | f | a | s | t |
//   |   ptr ---------------+-------------->| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |10 |11 |
//   |   len = 12, cap = 12 |                 ^                   ^
//   +----------------------+                 |                   |
//   | first: &str          |                 |                   |
//   |   ptr ---------------+-----------------+                   |
//   |   len = 4            |                                     |
//   +----------------------+                                     |
//   | rest: &str           |                                     |
//   |   ptr ---------------+-------------------------------------+
//   |   len = 7            |
//   +----------------------+
//
// Range shortcuts for slicing:
//   `&s[..end]`       is the same as `&s[0..end]`
//   `&s[start..]`     is the same as `&s[start..s.len()]`
//   `&s[..]`          borrows the entire sequence as a slice
//
// Careful with UTF-8: string slice indices are BYTE offsets and must land on a
// UTF-8 character boundary (or slicing panics at runtime). Plain ASCII bytes
// like `b' '` (space) are always single-byte boundaries.

// --- Part 2: Functions That Return a Slice of Their Input ---
//
// Because `first_word` returns `&str` pointing directly into `text`, the borrow
// checker ties the returned slice to `text`'s owner: as long as the caller keeps
// using the returned `&str`, the compiler forbids mutating or clearing the
// underlying `String` (`E0502`)!
fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b' ' {
            return &text[..index];
        }
        index += 1;
    }
    text
}

// Returns the slice after the first ASCII space, or `""` if there is no space.
fn tail_after_space(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b' ' {
            return &text[index + 1..];
        }
        index += 1;
    }
    ""
}

// --- Part 3: Array Slices (`&[T]` and `&mut [T]`) ---
//
// In Lesson 12, `sum_borrowed(values: &[i32; 5])` only worked on arrays of
// length 5. Changing the parameter to a slice `&[i32]` lets ONE function work
// on ANY array length AND on any sub-range like `&scores[1..4]`!
//
//   STACK
//   +---------------------------------+
//   | scores: [i32; 5]                |
//   |  [ 10 | 20 | 30 | 40 | 50 ]     |
//   |         ^                       |
//   |         |                       |
//   | window: &[i32]                  |
//   |   ptr --+   len = 3             |
//   +---------------------------------+
fn sum_slice(values: &[i32]) -> i32 {
    let mut total = 0;
    for value in values {
        total += *value;
    }
    total
}

// Mutable slices (`&mut [T]`) let you edit a borrowed range of elements in
// place without affecting elements outside the slice!
fn zero_negatives(values: &mut [i32]) {
    for value in values {
        if *value < 0 {
            *value = 0;
        }
    }
}

fn main() {
    // 1. Slicing a String with ranges (zero allocation):
    let sentence = String::from("Rust is fast");
    let first = &sentence[..4];
    let rest = &sentence[5..];
    println!("String slices: first='{first}', rest='{rest}'");

    // 2. Returning slices from functions:
    let phrase = String::from("borrow checker rules");
    let head = first_word(&phrase);
    let tail = tail_after_space(&phrase);
    println!("Split by space: head='{head}', tail='{tail}'");

    // 3. One `&[i32]` function works on arrays of ANY length and sub-ranges:
    let small = [1, 2, 3];
    let scores = [10, 20, 30, 40, 50];
    let window = &scores[1..4];
    println!(
        "Sum of 3-item array: {}, 5-item array: {}, middle window: {}",
        sum_slice(&small),
        sum_slice(&scores),
        sum_slice(window),
    );

    // 4. Editing ONLY a sub-slice with `&mut [i32]`:
    let mut readings = [-5, -2, 12, -8, -9];
    zero_negatives(&mut readings[1..4]);
    println!(
        "After zero_negatives on middle slice: [{}, {}, {}, {}, {}]",
        readings[0], readings[1], readings[2], readings[3], readings[4],
    );
}

// --- LESSON END ---

// KEY TAKEAWAYS:
// - A slice (`&str`, `&[T]`, `&mut [T]`) is a borrowed two-word fat pointer
//   `(ptr, len)` pointing directly into existing data with zero copying.
// - Range syntax `&s[..end]`, `&s[start..]`, `&s[start..end]`, and `&s[..]`
//   selects sub-slices; string slice boundaries must fall on UTF-8 char edges.
// - Functions taking `&str` and `&[T]` work on any string or array length and
//   any sub-range.
// - Because a returned slice borrows from its owner, mutating that owner while
//   the slice is still alive is rejected at compile time with `E0502`.

// Automated tests (`cargo test -p l14-slices`): `#[test]` marks each test
// function and `assert_eq!` checks that both sides match.
#[cfg(test)]
mod tests {
    use super::{first_word, sum_slice, tail_after_space, zero_negatives};

    #[test]
    fn splits_first_word_and_tail_without_allocating() {
        let phrase = String::from("borrow checker rules");
        assert_eq!(first_word(&phrase), "borrow");
        assert_eq!(tail_after_space(&phrase), "checker rules");

        assert_eq!(first_word("single"), "single");
        assert_eq!(tail_after_space("single"), "");
        assert_eq!(first_word(""), "");
        assert_eq!(tail_after_space(""), "");
    }

    #[test]
    fn sums_slices_of_any_length_including_empty() {
        let small = [1, 2, 3];
        let scores = [10, 20, 30, 40, 50];
        let empty: [i32; 0] = [];
        assert_eq!(sum_slice(&small), 6);
        assert_eq!(sum_slice(&scores), 150);
        assert_eq!(sum_slice(&scores[1..4]), 90);
        assert_eq!(sum_slice(&empty), 0);
    }

    #[test]
    fn mutates_only_the_borrowed_subslice() {
        let mut readings = [-5, -2, 12, -8, -9];
        zero_negatives(&mut readings[1..4]);
        assert_eq!(readings, [-5, 0, 12, 0, -9]);
    }
}
